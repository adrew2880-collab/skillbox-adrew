//! 세션마다 읽을 md를 직접 고른다.
//! 고른 목록은 이 PC에만 둔다 (~/.skillbox/reads.json): {세션 id: {"project": "아이디/이름", "md": [열쇠…]}}
//! 열쇠: "p" 프로젝트 공통 · "s:<노드 id>" 세션 md · "f:<경로>" md 파일 · "d:<이름>" 드라이브 파일(위치만)
use super::*;

/// Claude Code는 훅이 넣는 글이 10000자를 넘으면 앞부분만 넣는다. 넘치는 md는 경로만 주고 열어 읽게 한다.
pub const HOOK_MAX: usize = 9000;
/// 일반 채팅은 PC의 다른 파일을 못 여니 넉넉히 넣는다
pub const CHAT_MAX: usize = 60_000;

pub fn path() -> PathBuf {
    sb().join("reads.json")
}
fn default_keys(nodes: &Nodes, id: &str) -> Vec<String> {
    // 예전 가계도에서 읽던 것 중 위 세션과 붙어 있던 파일을 그대로 이어받는다
    let mut owners = ancestors(nodes, id);
    let mut k: Vec<String> = vec!["p".into()];
    k.extend(owners.iter().map(|a| format!("s:{a}")));
    owners.push(id.to_string());
    for (cid, n) in nodes {
        let also = n["also"].as_array().map(|a| a.iter().any(|x| owners.iter().any(|o| x.as_str() == Some(o)))).unwrap_or(false);
        if is_card(n) && (also || owners.contains(&parent_of(nodes, cid))) {
            if let Some(f) = n["file"].as_str() {
                let key = format!("{}:{f}", if is_md(n) { "f" } else { "d" });
                if !k.contains(&key) {
                    k.push(key);
                }
            }
        }
    }
    k
}
fn saved(sid: &str, full: &str) -> Option<Vec<String>> {
    let e = read_json(&path())[sid].clone();
    if e["project"].as_str() != Some(full) {
        return None;
    }
    Some(e["md"].as_array()?.iter().filter_map(|x| x.as_str().map(String::from)).collect())
}
fn node_of(nodes: &Nodes, sid: &str) -> Option<String> {
    nodes.iter().find(|(_, n)| n["sid"].as_str() == Some(sid)).map(|(k, _)| k.clone())
}
/// 이름이 바뀐 md 파일은 새 경로로
fn moved(root: &Path, keys: Vec<String>) -> Vec<String> {
    let m = rename::load(root);
    let mut out: Vec<String> = Vec::new();
    for k in keys {
        let k = match k.strip_prefix("f:") {
            Some(f) if !root.join(f).exists() => format!("f:{}", rename::now_path(root, &m, f, 0)),
            _ => k,
        };
        // 둘을 하나로 합쳤으면 한 번만
        if !out.contains(&k) {
            out.push(k);
        }
    }
    out
}
/// 이 세션의 목록과 적용했는지
fn keys_of(sid: &str, full: &str, nodes: &Nodes) -> (Vec<String>, bool) {
    if let Some(k) = saved(sid, full) {
        return (k, true);
    }
    match node_of(nodes, sid) {
        Some(id) => (default_keys(nodes, &id), nodes[id.as_str()]["synced"] != json!(false)),
        None => (vec!["p".into()], false),
    }
}

pub struct Found {
    pub full: String,
    pub root: PathBuf,
    pub nodes: Nodes,
    pub id: Option<String>,
    pub keys: Vec<String>,
}
/// 적용된 세션 찾기. 적용하지 않은 세션에는 아무것도 넣지 않는다
pub fn find(sid: &str) -> Option<Found> {
    let reg = read_json(&reg_path());
    let list = reg["list"].as_object()?;
    if let Some(full) = read_json(&path())[sid]["project"].as_str() {
        if let Some(root) = list.get(full).and_then(|e| e["path"].as_str()).map(PathBuf::from) {
            let (nodes, _) = read_tree(&root);
            return Some(Found { keys: moved(&root, saved(sid, full)?), id: node_of(&nodes, sid), full: full.into(), root, nodes });
        }
    }
    for (full, e) in list {
        let Some(root) = e["path"].as_str().map(PathBuf::from) else { continue };
        let (nodes, _) = read_tree(&root);
        if let Some(id) = node_of(&nodes, sid) {
            let (keys, on) = keys_of(sid, full, &nodes);
            return if on { Some(Found { keys: moved(&root, keys), full: full.clone(), root, nodes, id: Some(id) }) } else { None };
        }
    }
    None
}
/// 열쇠 → (이름, 저장소 안 경로). 지워졌거나 이상한 경로면 None
fn resolve(root: &Path, nodes: &Nodes, key: &str) -> Option<(String, String)> {
    if key == "p" {
        return Some(("프로젝트 공통".into(), ".sessions/PROJECT.md".into()));
    }
    let (kind, v) = key.split_once(':')?;
    match kind {
        "s" if nodes.get(v).map(|n| !is_card(n)).unwrap_or(false) => {
            let p = md_of(nodes, v, root);
            Some((name_of(nodes, v), p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/")))
        }
        "f" if safe_rel(v) && v.to_lowercase().ends_with(".md") => Some((v.rsplit('/').next().unwrap_or(v).into(), v.into())),
        "d" if drive_name_ok(v) => Some((v.into(), format!("drive/{v}"))),
        _ => None,
    }
}
fn body_of(root: &Path, rel: &str) -> String {
    let t = fs::read_to_string(root.join(rel)).unwrap_or_default();
    share::without_records(head::without(t.trim_start_matches('\u{feff}'))).0.trim().to_string()
}

/// 세션이 읽을 글: (글, 다시 넣을지 판단할 열쇠)
pub fn context(f: &Found, max: usize) -> (String, String) {
    let (_, pname) = split_full(&f.full);
    let own = f.id.as_ref().map(|i| md_of(&f.nodes, i, &f.root));
    let name = f.id.as_ref().map(|i| name_of(&f.nodes, i)).unwrap_or_default();
    let mut t = match &own {
        Some(p) => format!(
            "[adrew-project] 이 대화는 프로젝트 '{pname}'의 '{name}' 세션이에요.\n내 md: {}\n코드 폴더: {}\n\
             규칙: 작업을 끝내거나 중요한 걸 정하면 내 md의 '## 요약'(5줄 이내)과 '## 진행'만 고쳐요. \
             다른 세션의 md와 '## 자세한 기록' 칸은 고치지 않아요.\n",
            p.display(), f.root.display()
        ),
        None => format!(
            "[adrew-project] 이 대화는 프로젝트 '{pname}'에서 일해요.\n코드 폴더: {}\n\
             규칙: 아래 md는 읽기만 하고, 시키지 않으면 고치지 않아요. 이 세션의 md는 사용자가 skillbox 창에서 저장할 때 만들어져요.\n",
            f.root.display()
        ),
    };
    t += "세션 md의 '## 자세한 기록'에는 그 세션의 대화 전체가 있어요. 길어서 여기엔 뺐으니, 필요하면 그 부분만 검색해서 읽어요.\n";
    let news = share::team_news(&f.root);
    if !news.is_empty() {
        t += "\n## 팀원이 최근에 한 일\n";
        t += &news.chars().take(1200).collect::<String>();
        t += "\n";
    }
    const OWN: usize = 2000; // 내 md 자리는 늘 남겨 둔다
    let mut left = max.saturating_sub(OWN + 600 + t.chars().count());
    let (mut inline, mut later, mut drive, mut seen) = (String::new(), String::new(), String::new(), String::new());
    for k in &f.keys {
        if f.id.as_ref().map(|i| *k == format!("s:{i}")).unwrap_or(false) {
            continue;
        }
        let Some((title, rel)) = resolve(&f.root, &f.nodes, k) else { continue };
        if k.starts_with("d:") {
            let have = f.root.join(&rel).exists();
            drive += &format!("- {title}: {}{}\n", f.root.join(&rel).display(), if have { "" } else { " (아직 안 받음 → skillbox 창 프로젝트 칸의 드라이브에서 받기)" });
            continue;
        }
        let body = body_of(&f.root, &rel);
        if body.is_empty() {
            continue;
        }
        seen += &hash_str(&body); // 내용이 바뀌면 다시 넣는다
        let part = format!("\n### {title} ({rel})\n{body}\n");
        let n = part.chars().count();
        if n <= left {
            left -= n;
            inline += &part;
        } else {
            later += &format!("- {}\n", f.root.join(&rel).display());
        }
    }
    if !inline.is_empty() {
        t += "\n## 읽기로 고른 md\n";
        t += &inline;
    }
    if !later.is_empty() {
        t += "\n## 길어서 못 넣은 md: 답하기 전에 지금 이 파일들을 열어 읽어요 ('## 자세한 기록' 앞까지만)\n";
        t += &later;
    }
    if !drive.is_empty() {
        t += "\n## 드라이브 파일 (필요할 때 열어 봐요)\n";
        t += &drive;
    }
    let key = hash_str(&format!("{t}{seen}")); // 내 md는 뺀다: 내가 고친 걸 다시 넣지 않게
    if let Some(p) = own {
        let b = share::without_records(head::without(&fs::read_to_string(&p).unwrap_or_else(|_| md_template(&name)))).0;
        t += "\n## 내 md\n";
        t += &b.chars().take(OWN).collect::<String>();
        if b.chars().count() > OWN {
            t += "\n(뒤가 더 있어요. 고치기 전에 파일을 열어 읽어요)\n";
        }
    }
    (t, key)
}

/// 프로젝트 칸: 세션 목록과 고를 수 있는 md 목록
pub fn view(full: &str, root: &Path, nodes: &Nodes) -> (Vec<Value>, Vec<Value>) {
    let mut ses: Vec<Value> = share::chats_view(root, nodes);
    let has = |v: &[Value], id: &str| v.iter().any(|c| c["id"] == id);
    for (sid, title, at) in chats() {
        ses.push(json!({"id": sid, "t": node_of(nodes, &sid).map(|n| name_of(nodes, &n)).unwrap_or_else(|| format!("채팅: {title}")), "d": short_when(&at), "here": node_of(nodes, &sid).is_some()}));
    }
    // 방금 연, 아직 말을 걸지 않은 세션도 미리 고를 수 있게
    for s in sessions().iter().take(6).rev() {
        let v = session_view(s);
        let id = v["sid"].as_str().unwrap_or("");
        if v["name"].as_str().unwrap_or("").starts_with("새 세션 ") && v["d"].as_str().unwrap_or("").starts_with("오늘") && !has(&ses, id) {
            ses.insert(0, json!({"id": id, "t": v["name"], "d": v["d"], "here": s["cwd"].as_str().map(|c| Path::new(c).starts_with(root)).unwrap_or(false)}));
        }
    }
    for c in ses.iter_mut() {
        let id = c["id"].as_str().unwrap_or("").to_string();
        let (k, on) = keys_of(&id, full, nodes);
        let other = read_json(&path())[id.as_str()]["project"].as_str().filter(|p| *p != full).map(|p| split_full(p).1);
        c["nid"] = json!(node_of(nodes, &id));
        c["reads"] = json!(moved(root, k).into_iter().filter(|k| resolve(root, nodes, k).is_some()).collect::<Vec<_>>());
        c["on"] = json!(on);
        c["other"] = json!(other);
    }
    let mut mds: Vec<Value> = Vec::new();
    let mut add = |k: String, by: &str| {
        let Some((t, rel)) = resolve(root, nodes, &k) else { return };
        let (n, s) = if k.starts_with("d:") {
            (0, String::new())
        } else {
            let b = body_of(root, &rel);
            let top = head::split(&fs::read_to_string(root.join(&rel)).unwrap_or_default()).0.map(|h| h.lines.join("\n")).filter(|t| !t.is_empty());
            let s = top.or_else(|| summary(&b).into_iter().find(|l| l != "아직 없음")).or_else(|| if k.starts_with("f:") { md_preview(&b).into_iter().next() } else { None });
            (b.chars().count(), s.unwrap_or_default())
        };
        mds.push(json!({"k": k, "t": t, "rel": rel, "by": by, "n": n, "s": s.chars().take(300).collect::<String>()}));
    };
    add("p".into(), "");
    let mut ids: Vec<(i64, &String)> = nodes.iter().filter(|(_, n)| !is_card(n)).map(|(k, n)| (-n["ord"].as_i64().unwrap_or(0), k)).collect();
    ids.sort();
    for (_, id) in ids {
        add(format!("s:{id}"), nodes[id.as_str()]["owner"].as_str().unwrap_or(""));
    }
    for f in list_md(root) {
        add(format!("f:{f}"), "");
    }
    for f in drive_view(full, root)["files"].as_array().into_iter().flatten() {
        if let Some(n) = f["name"].as_str() {
            add(format!("d:{n}"), "");
        }
    }
    (ses, mds)
}

/// 고른 md를 세션에 적용. 그 세션의 다음 메시지부터 읽는다
pub fn do_read(sid: &str, payload: &str) -> R {
    let Some((full, root, _)) = cur_entry() else { return (false, "프로젝트를 먼저 고르세요".into(), true) };
    let Ok(list) = serde_json::from_str::<Vec<String>>(payload) else { return (false, "고른 목록을 읽지 못했어요 → 다시 눌러 주세요".into(), true) };
    let (nodes, _) = read_tree(&root);
    let mut keys: Vec<String> = Vec::new();
    for k in list {
        if resolve(&root, &nodes, &k).is_some() && !keys.contains(&k) {
            keys.push(k);
        }
    }
    let n = keys.len();
    edit_json(&path(), |m| {
        m.insert(sid.to_string(), json!({"project": full, "md": keys}));
    });
    edit_json(&injected_path(), |m| {
        m.remove(sid);
    });
    (true, format!("md {n}개를 적용했어요 → 그 세션에 다음 메시지를 보내면 읽어요"), true)
}
fn favs_path() -> PathBuf {
    sb().join("favs.json")
}
/// 이 PC의 즐겨찾기: {"아이디/이름": [열쇠…]}
pub fn favs(full: &str, root: &Path) -> Vec<String> {
    moved(root, read_json(&favs_path())[full].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect())
}
/// 즐겨찾기 켜고 끄기
pub fn do_star(key: &str) -> R {
    let Some((full, root, _)) = cur_entry() else { return (false, "프로젝트를 먼저 고르세요".into(), true) };
    let mut l = favs(&full, &root);
    let on = !l.iter().any(|k| k == key);
    if on { l.push(key.into()) } else { l.retain(|k| k != key) }
    edit_json(&favs_path(), |m| {
        m.insert(full, json!(l));
    });
    (true, if on { "즐겨찾기에 넣었어요 → 목록 맨 위에 보여요" } else { "즐겨찾기에서 뺐어요" }.into(), true)
}
/// 새 md 만들고 열기. 깃허브에는 [저장소에 올리기] 때 같이 올라간다
pub fn do_mdnew(name: &str) -> R {
    let Some((_, root, _)) = cur_entry() else { return (false, "프로젝트를 먼저 고르세요".into(), true) };
    let name = name.trim();
    let nm = fname(if name.to_lowercase().ends_with(".md") { &name[..name.len() - 3] } else { name });
    let dir = root.join(".sessions").join("_md");
    let p = dir.join(format!("{nm}.md"));
    if p.exists() {
        return (false, format!("{nm}.md가 이미 있어요 → 다른 이름을 쓰세요"), true);
    }
    if let Err(e) = fs::create_dir_all(&dir).and_then(|_| fs::write(&p, format!("{}# {nm}\n\n", head::blank()))) {
        return (false, format!("md를 만들지 못했어요: {e}"), true);
    }
    let _ = share::do_md(&format!(".sessions/_md/{nm}.md"));
    (true, format!("{nm}.md를 만들었어요 → 내용을 적고 저장하세요"), true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn picks() {
        let root = std::env::temp_dir().join(format!("sbreads{}", std::process::id()));
        let s = root.join(".sessions");
        fs::create_dir_all(&s).unwrap();
        let nodes: Nodes = json!({"a":{"name":"전투","parent":"p","ord":1,"sid":"x"},"b":{"name":"UI","parent":"a","ord":2,"sid":"y"},
            "m":{"type":"md","name":"기획.md","file":"기획.md","parent":"a"}}).as_object().unwrap().clone();
        fs::write(s.join("전투.md"), "# 전투\n\n## 요약\n- 보스 완성\n").unwrap();
        fs::write(root.join("기획.md"), "가".repeat(12_000)).unwrap();
        // 예전 연결: 위 세션과 붙어 있던 md를 이어받는다
        assert_eq!(default_keys(&nodes, "b"), vec!["p", "s:a", "f:기획.md"]);
        let mut f = Found { full: "me/game".into(), root: root.clone(), nodes, id: Some("b".into()), keys: vec!["s:a".into(), "f:기획.md".into(), "f:../밖.md".into()] };
        let (t, k) = context(&f, HOOK_MAX);
        assert!(t.contains("보스 완성") && t.contains("못 넣은 md") && !t.contains("밖.md"));
        assert!(t.chars().count() < 10_000);
        // 고르지 않은 것은 안 넣는다
        f.keys = vec![];
        let (t2, k2) = context(&f, HOOK_MAX);
        assert!(!t2.contains("보스 완성") && k != k2);
        // 못 넣은 긴 md도 바뀌면 다시 알린다
        f.keys = vec!["f:기획.md".into()];
        let a = context(&f, HOOK_MAX).1;
        fs::write(root.join("기획.md"), "나".repeat(12_000)).unwrap();
        assert_ne!(a, context(&f, HOOK_MAX).1);
        let _ = fs::remove_dir_all(&root);
    }
}
