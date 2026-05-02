use anyhow::{Context, Result};
use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;

const BASE: &str = "https://laws.e-gov.go.jp/api/2";

#[derive(Clone)]
pub struct EgovClient {
    http: reqwest::Client,
}

#[derive(Debug, Clone)]
pub struct SearchHit {
    pub law_id: String,
    pub law_num: String,
    pub title: String,
    pub snippet: String,
}

#[derive(Debug, Clone)]
pub struct LawDocument {
    #[allow(dead_code)]
    pub law_id: String,
    pub title: String,
    pub law_num: String,
    pub body: String,
    pub articles: Vec<Article>,
}

#[derive(Debug, Clone)]
pub struct Revision {
    #[allow(dead_code)]
    pub revision_id: String,
    #[allow(dead_code)]
    pub law_title: String,
    pub amendment_law_title: String,
    pub amendment_law_num: String,
    pub amendment_promulgate_date: String,
    pub amendment_enforcement_date: String,
    pub category: String,
    pub repeal_status: String,
}

#[derive(Debug, Clone)]
pub struct Article {
    /// "第3条" や "第十二条" のような表示用ヘッダ
    pub header: String,
    /// 本文（複数行）
    pub body: String,
    /// `body` の `LawDocument.body` 内における先頭行インデックス（0-based）
    pub start_line: usize,
}

#[derive(Debug, Deserialize)]
struct KeywordResponse {
    #[serde(default)]
    items: Vec<KeywordItem>,
}

#[derive(Debug, Deserialize)]
struct KeywordItem {
    #[serde(default)]
    law_info: Value,
    #[serde(default)]
    revision_info: Value,
    #[serde(default)]
    sentences: Vec<Value>,
}

impl EgovClient {
    pub fn new() -> Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent("deeplaw/0.1 (+https://github.com/) Rust TUI")
            .timeout(Duration::from_secs(60))
            .build()?;
        Ok(Self { http })
    }

    pub async fn search(&self, keyword: &str, limit: u32) -> Result<Vec<SearchHit>> {
        let url = format!("{BASE}/keyword");
        let resp = self
            .http
            .get(&url)
            .query(&[
                ("keyword", keyword),
                ("limit", &limit.to_string()),
                ("response_format", "json"),
                ("highlight_tag", "none"),
                ("sentence_text_size", "120"),
            ])
            .send()
            .await
            .with_context(|| format!("GET {url}"))?
            .error_for_status()?;

        let parsed: KeywordResponse = resp.json().await.context("parse keyword response")?;
        let mut hits = Vec::with_capacity(parsed.items.len());
        for item in parsed.items {
            let law_id = pick_str(&item.law_info, "law_id").unwrap_or_default();
            let law_num = pick_str(&item.law_info, "law_num").unwrap_or_default();
            let title = pick_str(&item.revision_info, "law_title")
                .or_else(|| pick_str(&item.revision_info, "law_title_kana"))
                .unwrap_or_else(|| "(無題)".to_string());
            let snippet = item
                .sentences
                .iter()
                .filter_map(|s| pick_str(s, "text").or_else(|| pick_str(s, "sentence")))
                .next()
                .unwrap_or_default();
            if law_id.is_empty() {
                continue;
            }
            hits.push(SearchHit {
                law_id,
                law_num,
                title,
                snippet: clean_inline(&snippet),
            });
        }
        Ok(hits)
    }

    pub async fn fetch_revisions(&self, law_id_or_num: &str) -> Result<Vec<Revision>> {
        let url = format!("{BASE}/law_revisions/{law_id_or_num}");
        let resp = self
            .http
            .get(&url)
            .query(&[("response_format", "json")])
            .send()
            .await
            .with_context(|| format!("GET {url}"))?
            .error_for_status()?;
        let v: Value = resp.json().await.context("parse law_revisions")?;
        // Find an array of revision objects (typically at top-level "revisions" or similar)
        let arr = find_revisions_array(&v).cloned().unwrap_or_default();
        let mut out = Vec::with_capacity(arr.len());
        for it in arr {
            out.push(Revision {
                revision_id:                 pick_str_recursive(&it, "law_revision_id").unwrap_or_default(),
                law_title:                   pick_str_recursive(&it, "law_title").unwrap_or_default(),
                amendment_law_title:         pick_str_recursive(&it, "amendment_law_title").unwrap_or_default(),
                amendment_law_num:           pick_str_recursive(&it, "amendment_law_num").unwrap_or_default(),
                amendment_promulgate_date:   pick_str_recursive(&it, "amendment_promulgate_date").unwrap_or_default(),
                amendment_enforcement_date:  pick_str_recursive(&it, "amendment_enforcement_date").unwrap_or_default(),
                category:                    pick_str_recursive(&it, "category").unwrap_or_default(),
                repeal_status:               pick_str_recursive(&it, "repeal_status").unwrap_or_default(),
            });
        }
        // Sort by enforcement date desc (newest first)
        out.sort_by(|a, b| b.amendment_enforcement_date.cmp(&a.amendment_enforcement_date));
        Ok(out)
    }

    pub async fn fetch_law(&self, law_id: &str) -> Result<LawDocument> {
        let url = format!("{BASE}/law_data/{law_id}");
        let resp = self
            .http
            .get(&url)
            .query(&[
                ("response_format", "json"),
                ("law_full_text_format", "json"),
            ])
            .send()
            .await
            .with_context(|| format!("GET {url}"))?
            .error_for_status()?;

        let v: Value = resp.json().await.context("parse law_data response")?;

        let title = pick_str(&v, "law_title")
            .or_else(|| find_key(&v, "law_title"))
            .or_else(|| find_key(&v, "LawTitle"))
            .unwrap_or_else(|| "(無題)".to_string());
        let law_num = pick_str(&v, "law_num")
            .or_else(|| find_key(&v, "law_num"))
            .or_else(|| find_key(&v, "LawNum"))
            .unwrap_or_default();

        let mut out = String::new();
        out.push_str(&title);
        out.push('\n');
        if !law_num.is_empty() {
            out.push('（');
            out.push_str(&law_num);
            out.push_str("）\n");
        }
        out.push('\n');

        let body_root = find_value(&v, "law_full_text").unwrap_or(&v);
        render_node(body_root, &mut out, 0);

        let articles = parse_articles(&out);

        Ok(LawDocument {
            law_id: law_id.to_string(),
            title,
            law_num,
            body: out,
            articles,
        })
    }
}

/// 本文文字列から「第N条」で始まるブロックを取り出す。
/// 章タイトル ("第一章 …") などは除外する。
fn parse_articles(body: &str) -> Vec<Article> {
    let mut out: Vec<Article> = Vec::new();
    let mut current: Option<Article> = None;

    for (i, line) in body.lines().enumerate() {
        if is_article_header(line) {
            if let Some(a) = current.take() {
                out.push(a);
            }
            current = Some(Article {
                header: line.trim().to_string(),
                body: String::new(),
                start_line: i,
            });
        } else if let Some(a) = current.as_mut() {
            a.body.push_str(line);
            a.body.push('\n');
        }
    }
    if let Some(a) = current {
        out.push(a);
    }
    out
}

fn is_article_header(line: &str) -> bool {
    let t = line.trim_start();
    if !t.starts_with('第') {
        return false;
    }
    // "第N条" / "第N条 …" を許容、"第一章 …" などは除外
    let head: String = t.chars().take(20).collect();
    let cut = head.find(' ').unwrap_or(head.len());
    let prefix = &head[..cut];
    prefix.ends_with('条') || prefix.ends_with("条の")
        || (prefix.ends_with("項") && prefix.starts_with("第")
            && prefix.contains('条'))
}

fn pick_str(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(|x| x.as_str()).map(|s| s.to_string())
}

fn pick_str_recursive(v: &Value, key: &str) -> Option<String> {
    if let Some(s) = pick_str(v, key) {
        return Some(s);
    }
    match v {
        Value::Object(map) => {
            for (_, child) in map {
                if let Some(s) = pick_str_recursive(child, key) {
                    return Some(s);
                }
            }
            None
        }
        _ => None,
    }
}

fn find_revisions_array(v: &Value) -> Option<&Vec<Value>> {
    match v {
        Value::Object(map) => {
            for (k, child) in map {
                if k == "revisions" || k == "items" {
                    if let Value::Array(a) = child {
                        return Some(a);
                    }
                }
                if let Some(found) = find_revisions_array(child) {
                    return Some(found);
                }
            }
            None
        }
        Value::Array(a) => {
            // top-level array
            if a.iter().any(|it| it.get("law_revision_id").is_some() || it.get("amendment_law_title").is_some()) {
                return Some(a);
            }
            for it in a {
                if let Some(found) = find_revisions_array(it) {
                    return Some(found);
                }
            }
            None
        }
        _ => None,
    }
}

fn find_key(v: &Value, key: &str) -> Option<String> {
    match v {
        Value::Object(map) => {
            if let Some(Value::String(s)) = map.get(key) {
                return Some(s.clone());
            }
            for (_, child) in map {
                if let Some(found) = find_key(child, key) {
                    return Some(found);
                }
            }
            None
        }
        Value::Array(arr) => arr.iter().find_map(|c| find_key(c, key)),
        _ => None,
    }
}

fn find_value<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(map) => {
            if let Some(found) = map.get(key) {
                return Some(found);
            }
            for (_, child) in map {
                if let Some(f) = find_value(child, key) {
                    return Some(f);
                }
            }
            None
        }
        Value::Array(arr) => arr.iter().find_map(|c| find_value(c, key)),
        _ => None,
    }
}

fn render_node(node: &Value, out: &mut String, depth: usize) {
    match node {
        Value::Object(map) => {
            let tag = map.get("tag").and_then(|v| v.as_str()).unwrap_or("");
            let attr = map.get("attr");

            let prefix = match tag {
                "Part" | "Chapter" | "Section" | "Subsection" | "Division" => Some("\n"),
                "Article" => Some("\n"),
                "Paragraph" => Some(""),
                _ => None,
            };

            if matches!(tag, "ArticleTitle" | "ArticleCaption" | "ChapterTitle"
                | "SectionTitle" | "PartTitle" | "SubsectionTitle" | "DivisionTitle")
            {
                if !out.ends_with('\n') {
                    out.push('\n');
                }
                let text = collect_text(node);
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    out.push_str(trimmed);
                    out.push('\n');
                }
                return;
            }

            if tag == "Sentence" {
                let text = collect_text(node);
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    out.push_str(trimmed);
                    out.push('\n');
                }
                return;
            }

            if tag == "ParagraphNum" || tag == "ItemTitle" {
                let text = collect_text(node);
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    out.push_str(trimmed);
                    out.push(' ');
                }
                return;
            }

            if let Some(p) = prefix {
                if !p.is_empty() && !out.ends_with('\n') {
                    out.push_str(p);
                }
                if let Some(Value::Object(a)) = attr {
                    if let Some(Value::String(num)) = a.get("Num") {
                        if tag == "Article" {
                            out.push_str(&format!("第{}条 ", num));
                        }
                    }
                }
            }

            if let Some(children) = map.get("children") {
                render_node(children, out, depth + 1);
            } else {
                for (_, child) in map {
                    if child.is_object() || child.is_array() {
                        render_node(child, out, depth + 1);
                    }
                }
            }
        }
        Value::Array(arr) => {
            for c in arr {
                render_node(c, out, depth);
            }
        }
        Value::String(s) => {
            let t = s.trim();
            if !t.is_empty() {
                out.push_str(t);
            }
        }
        _ => {}
    }
}

fn collect_text(v: &Value) -> String {
    let mut s = String::new();
    walk_text(v, &mut s);
    s
}

fn walk_text(v: &Value, out: &mut String) {
    match v {
        Value::String(s) => out.push_str(s),
        Value::Array(arr) => {
            for c in arr {
                walk_text(c, out);
            }
        }
        Value::Object(map) => {
            if let Some(children) = map.get("children") {
                walk_text(children, out);
            } else {
                for (k, child) in map {
                    if k == "tag" || k == "attr" {
                        continue;
                    }
                    walk_text(child, out);
                }
            }
        }
        _ => {}
    }
}

fn clean_inline(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            '\n' | '\r' if !in_tag => out.push(' '),
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.trim().to_string()
}
