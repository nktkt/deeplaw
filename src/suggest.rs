/// よく検索される日本の法令名・キーワードの静的辞書。
/// 検索バーの入力中にプレフィックス/部分一致でフィルタして候補表示する。
pub const STATIC: &[&str] = &[
    // 基本六法 + 周辺
    "日本国憲法",
    "民法",
    "商法",
    "会社法",
    "刑法",
    "刑事訴訟法",
    "民事訴訟法",
    "民事執行法",
    "民事保全法",
    "破産法",
    "民事再生法",
    "会社更生法",
    // 労働
    "労働基準法",
    "労働契約法",
    "労働組合法",
    "労働安全衛生法",
    "労働者災害補償保険法",
    "雇用保険法",
    "男女雇用機会均等法",
    "育児休業、介護休業等育児又は家族介護を行う労働者の福祉に関する法律",
    "最低賃金法",
    "パートタイム・有期雇用労働法",
    // 行政
    "行政手続法",
    "行政不服審査法",
    "行政事件訴訟法",
    "国家公務員法",
    "地方公務員法",
    "地方自治法",
    "公職選挙法",
    "政治資金規正法",
    "国会法",
    "情報公開法",
    "公文書管理法",
    // 個人情報・IT
    "個人情報の保護に関する法律",
    "電気通信事業法",
    "不正アクセス行為の禁止等に関する法律",
    "プロバイダ責任制限法",
    "電子署名及び認証業務に関する法律",
    "サイバーセキュリティ基本法",
    "マイナンバー法",
    // 知財
    "著作権法",
    "特許法",
    "実用新案法",
    "意匠法",
    "商標法",
    "不正競争防止法",
    "種苗法",
    // 経済・独禁
    "私的独占の禁止及び公正取引の確保に関する法律",
    "下請代金支払遅延等防止法",
    "消費者契約法",
    "消費者基本法",
    "特定商取引に関する法律",
    "景品表示法",
    "製造物責任法",
    "金融商品取引法",
    "銀行法",
    "保険業法",
    // 税
    "所得税法",
    "法人税法",
    "消費税法",
    "相続税法",
    "国税通則法",
    "地方税法",
    // 社会保障・医療
    "健康保険法",
    "国民健康保険法",
    "厚生年金保険法",
    "国民年金法",
    "介護保険法",
    "児童福祉法",
    "母子保健法",
    "障害者総合支援法",
    "医療法",
    "医薬品、医療機器等の品質、有効性及び安全性の確保等に関する法律",
    // 教育
    "教育基本法",
    "学校教育法",
    "学校保健安全法",
    // 交通・運輸
    "道路交通法",
    "道路運送法",
    "道路運送車両法",
    "航空法",
    "鉄道事業法",
    // その他
    "食品衛生法",
    "食品安全基本法",
    "食品表示法",
    "消防法",
    "災害対策基本法",
    "環境基本法",
    "廃棄物の処理及び清掃に関する法律",
    "建築基準法",
    "都市計画法",
    "宅地建物取引業法",
    "借地借家法",
    "民法等の一部を改正する法律",
    // よく使うキーワード
    "個人情報",
    "労働時間",
    "残業",
    "ハラスメント",
    "解雇",
    "離婚",
    "相続",
    "遺言",
    "養育費",
    "損害賠償",
    "契約",
    "著作権侵害",
    "特許侵害",
    "商標",
    "AI",
    "暗号資産",
    "未成年",
    "成年後見",
    "セクハラ",
    "パワハラ",
    "テレワーク",
];

/// `query` を含む候補を最大 `limit` 件返す。
/// プレフィックス一致を優先し、次に部分一致。重複は除く。
pub fn suggest(query: &str, history: &[String], limit: usize) -> Vec<String> {
    let q = query.trim();
    if q.is_empty() {
        return history.iter().rev().take(limit).cloned().collect();
    }

    let mut prefix: Vec<String> = Vec::new();
    let mut contains: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();

    let push_to = |bucket: &mut Vec<String>, s: &str, seen: &mut std::collections::HashSet<String>| {
        if seen.insert(s.to_string()) {
            bucket.push(s.to_string());
        }
    };

    // 履歴を最優先でチェック (新しい順)
    for h in history.iter().rev() {
        if h == q {
            continue;
        }
        if h.starts_with(q) {
            push_to(&mut prefix, h, &mut seen);
        } else if h.contains(q) {
            push_to(&mut contains, h, &mut seen);
        }
    }

    for s in STATIC {
        if s.starts_with(q) {
            push_to(&mut prefix, s, &mut seen);
        } else if s.contains(q) {
            push_to(&mut contains, s, &mut seen);
        }
    }

    let mut out = Vec::with_capacity(limit);
    for v in prefix.into_iter().chain(contains.into_iter()) {
        if out.len() >= limit {
            break;
        }
        out.push(v);
    }
    out
}
