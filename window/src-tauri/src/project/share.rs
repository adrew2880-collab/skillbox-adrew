//! 세션 하나 = md 하나.
//! [저장]        고른 세션의 대화 전체를 그 세션 md에 적고 이 PC의 깃 기록에 남긴다 (커밋)
//! [저장소에 올리기] 저장 안 한 게 있으면 저장하고 → 친구 것을 받아 합치고 → 깃허브에 올린다 (푸시)
//! 변경 기록      깃 기록을 읽어 누가·언제·어느 세션에서·무엇을 했는지 보여 준다
use super::*;
use std::sync::OnceLock;

const MAX_RECORD: usize = 2_000_000;
const AUTO: &str = "<!-- auto:";

fn rx(cell: &'static OnceLock<Regex>, p: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(p).unwrap())
}

// ---------- 대화 읽기 ----------
struct Msg {
    me: bool,
    at: String,
    text: String,
    files: Vec<String>,
}
/// 앱이 끼워 넣은 꼬리표를 빼고 사람이 읽을 글만 남긴다
fn clean(t: &str) -> String {
    static RS: OnceLock<Vec<Regex>> = OnceLock::new();
    let rs = RS.get_or_init(|| {
        ["system-reminder", "local-command-caveat", "local-command-stdout", "local-command-stderr", "command-message", "command-name", "command-args",
         "task-notification", "agent-message", "side-sessions-event", "ci-monitor-event", "tools-used-before-summary", "ide_opened_file", "ide_selection"]
            .iter()
            .map(|n| Regex::new(&format!(r"(?s)<{n}(?: [^>]*)?>.*?</{n}(?: [^>]*)?>")).unwrap())
            .collect()
    });
    let mut s = t.to_string();
    if s.contains('<') {
        for r in rs {
            s = r.replace_all(&s, "").to_string();
        }
    }
    // 기록 칸의 시작·끝 표시와 헷갈리지 않게
    s.replace("<!--", "<!- -").trim().to_string()
}
/// 토큰·비밀번호처럼 보이는 글자를 가린다
pub fn mask(t: &str) -> String {
    static KEYS: OnceLock<Regex> = OnceLock::new();
    static PAIR: OnceLock<Regex> = OnceLock::new();
    let k = rx(&KEYS, r"(?s)gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|sk-[A-Za-z0-9_-]{20,}|AKIA[0-9A-Z]{16}|AIza[0-9A-Za-z_-]{30,}|xox[baprs]-[0-9A-Za-z-]{10,}|eyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]+|-----BEGIN [A-Z ]*PRIVATE KEY-----.*?-----END [A-Z ]*PRIVATE KEY-----|\b\d{6}-[1-4]\d{6}\b|\b\d{4}-\d{4}-\d{4}-\d{4}\b");
    let p = rx(&PAIR, r#"(?i)(password|passwd|비밀번호|secret|api[_-]?key|access[_-]?token)(["']?\s*[:=]\s*["']?)([^\s"'`,;]{8,})"#);
    let s = k.replace_all(t, "[가림]");
    p.replace_all(&s, |c: &regex::Captures| {
        let v = &c[3];
        if v.chars().any(|x| x.is_ascii_digit()) && v.chars().any(|x| x.is_alphabetic()) {
            format!("{}{}[가림]", &c[1], &c[2])
        } else {
            c[0].to_string()
        }
    })
    .to_string()
}
fn local_time(ts: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(ts).map(|t| t.with_timezone(&chrono::Local).format("%m-%d %H:%M").to_string()).unwrap_or_default()
}
fn read_msgs(raw: &str) -> Vec<Msg> {
    let mut out: Vec<Msg> = Vec::new();
    for line in raw.lines() {
        if !line.contains("\"type\":\"user\"") && !line.contains("\"type\":\"assistant\"") {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
        let ty = v["type"].as_str().unwrap_or("");
        if (ty != "user" && ty != "assistant") || v["isMeta"] == true || v["isSidechain"] == true || v["isCompactSummary"] == true {
            continue;
        }
        let me = ty == "user";
        let c = &v["message"]["content"];
        let mut text = String::new();
        let mut files: Vec<String> = Vec::new();
        if let Some(s) = c.as_str() {
            text = s.to_string();
        }
        for p in c.as_array().into_iter().flatten() {
            if p["type"] == "text" {
                text.push_str(p["text"].as_str().unwrap_or(""));
                text.push('\n');
            } else if p["type"] == "tool_use" && ["Edit", "Write", "MultiEdit", "NotebookEdit"].contains(&p["name"].as_str().unwrap_or("")) {
                if let Some(f) = p["input"]["file_path"].as_str().or_else(|| p["input"]["notebook_path"].as_str()) {
                    files.push(f.to_string());
                }
            }
        }
        let text = clean(&text);
        if text.is_empty() && files.is_empty() {
            continue;
        }
        let at = local_time(v["timestamp"].as_str().unwrap_or(""));
        match out.last_mut() {
            // Claude가 이어서 한 말은 한 덩어리로
            Some(l) if !me && !l.me => {
                if !text.is_empty() {
                    if !l.text.is_empty() {
                        l.text.push_str("\n\n");
                    }
                    l.text.push_str(&text);
                }
                for f in files {
                    if !l.files.contains(&f) {
                        l.files.push(f);
                    }
                }
            }
            _ => out.push(Msg { me, at, text, files }),
        }
    }
    out
}
fn record(msgs: &[Msg], owner: &str, key: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut total = 0;
    let mut cut = 0;
    for (i, m) in msgs.iter().enumerate().rev() {
        let mut s = format!("### {} · {}\n\n{}\n", if m.me { owner } else { "Claude" }, m.at, mask(&m.text));
        if !m.files.is_empty() {
            s += &format!("\n고친 파일: {}\n", m.files.iter().map(|f| format!("`{f}`")).collect::<Vec<_>>().join(", "));
        }
        total += s.len();
        if total > MAX_RECORD {
            cut = i + 1;
            break;
        }
        parts.push(s);
    }
    parts.reverse();
    let last = msgs.last().map(|m| m.at.as_str()).unwrap_or("");
    let note = if cut > 0 { format!(" · 너무 길어서 맨 앞 {cut}개는 뺐어요") } else { String::new() };
    format!(
        "<!-- skillbox:record:{key} -->\n## 자세한 기록 · {owner}\n\n대화 {}개 · 마지막 {last}{note}\n\n{}\n<!-- /skillbox:record:{key} -->",
        msgs.len(),
        parts.join("\n")
    )
}

// ---------- 세션 md ----------
fn split_records(text: &str) -> (String, Vec<(String, String)>) {
    static R: OnceLock<Regex> = OnceLock::new();
    let r = rx(&R, r"(?s)<!-- skillbox:record:([\w-]+) -->.*?<!-- /skillbox:record:[\w-]+ -->");
    let recs = r.captures_iter(text).map(|c| (c[1].to_string(), c[0].to_string())).collect();
    (r.replace_all(text, "").trim_end().to_string(), recs)
}
/// 세션이 읽는 글: 자세한 기록은 빼고 앞부분만 (토큰 절약)
pub fn without_records(text: &str) -> (String, bool) {
    let (t, r) = split_records(text);
    (t, !r.is_empty())
}
/// 세션이나 채팅이 md를 통째로 새로 써도 자세한 기록은 남긴다
pub fn keep_records(new: &str, old: &str) -> String {
    let (t, have) = split_records(new);
    let mut recs = split_records(old).1;
    for (k, v) in have {
        recs.retain(|x| x.0 != k);
        recs.push((k, v));
    }
    join_md(&t, &recs)
}
fn join_md(body: &str, recs: &[(String, String)]) -> String {
    let mut s = body.trim_end().to_string();
    for (_, r) in recs {
        s += "\n\n";
        s += r;
    }
    s + "\n"
}
fn put_record(old: &str, name: &str, key: &str, rec: Option<String>) -> String {
    let (mut body, mut recs) = split_records(old);
    if body.trim().is_empty() {
        body = md_template(name);
    }
    if let Some(r) = rec {
        match recs.iter_mut().find(|x| x.0 == key) {
            Some(x) => x.1 = r,
            None => recs.push((key.to_string(), r)),
        }
    }
    join_md(&body, &recs)
}
/// "## 요약" 칸 채우기. 사람이나 세션이 직접 쓴 요약은 건드리지 않는다
fn put_summary(text: &str, lines: &[String]) -> String {
    let (body, recs) = split_records(text);
    let ls: Vec<&str> = body.lines().collect();
    let Some(i) = ls.iter().position(|l| l.trim_start().starts_with("## 요약")) else { return text.to_string() };
    let j = ls[i + 1..].iter().position(|l| l.starts_with("## ")).map(|k| i + 1 + k).unwrap_or(ls.len());
    let cur = ls[i + 1..j].join("\n").trim().to_string();
    let auto = ls[i].contains(&format!("{AUTO}{} -->", hash_str(&cur)));
    if !(cur.is_empty() || cur == "- 아직 없음" || auto) || lines.is_empty() {
        return text.to_string();
    }
    let new = lines.join("\n");
    let mut o: Vec<String> = ls[..i].iter().map(|s| s.to_string()).collect();
    o.push(format!("## 요약 {AUTO}{} -->", hash_str(&new)));
    o.push(new);
    o.push(String::new());
    o.extend(ls[j..].iter().map(|s| s.to_string()));
    join_md(&o.join("\n"), &recs)
}

// ---------- 세션 고르기 ----------
fn all_chats() -> HashMap<String, (PathBuf, std::time::SystemTime)> {
    let mut m = HashMap::new();
    for d in fs::read_dir(home().join(".claude").join("projects")).into_iter().flatten().flatten() {
        for f in fs::read_dir(d.path()).into_iter().flatten().flatten() {
            let n = f.file_name().to_string_lossy().to_string();
            let Some(id) = n.strip_suffix(".jsonl") else { continue };
            if id.starts_with("agent-") {
                continue;
            }
            let Ok(t) = f.metadata().and_then(|x| x.modified()) else { continue };
            if m.get(id).map(|(_, o)| *o < t).unwrap_or(true) {
                m.insert(id.to_string(), (f.path(), t));
            }
        }
    }
    m
}
fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}
pub fn chats_view(root: &Path, nodes: &Nodes) -> Vec<Value> {
    let files = all_chats();
    let here: HashSet<String> = chat_files(root).iter().filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().to_string())).collect();
    let node_of = |sid: &str| nodes.iter().find(|(_, n)| n["sid"].as_str() == Some(sid)).map(|(k, _)| k.clone());
    let mut ids: HashSet<String> = here.clone();
    ids.extend(sessions().iter().filter_map(|s| s["sid"].as_str().map(String::from)));
    ids.extend(nodes.values().filter_map(|n| n["sid"].as_str().map(String::from)));
    let mut v: Vec<(std::time::SystemTime, String, PathBuf)> = ids.into_iter().filter_map(|i| files.get(&i).map(|(p, t)| (*t, i.clone(), p.clone()))).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0));
    let mut out: Vec<Value> = Vec::new();
    for (t, id, p) in v {
        let nid = node_of(&id);
        let mut title = nid.as_ref().map(|n| name_of(nodes, n)).unwrap_or_default();
        if title.is_empty() {
            title = chat_title(&p);
        }
        if title.is_empty() || title.starts_with("Follow the instructions at the top") {
            continue;
        }
        let dt: chrono::DateTime<chrono::Local> = t.into();
        let md = nid.as_ref().map(|n| rel(root, &md_of(nodes, n, root))).unwrap_or_default();
        out.push(json!({"id": id, "t": title, "d": when(dt.timestamp()), "md": md, "here": here.contains(&id) || nid.is_some()}));
        if out.len() >= 20 {
            break;
        }
    }
    for f in fs::read_dir(sb().join("inbox")).into_iter().flatten().flatten() {
        let p = f.path();
        if p.extension().map(|e| e != "json").unwrap_or(true) {
            continue;
        }
        let j = read_json(&p);
        if let (Some(t), Some(stem)) = (j["t"].as_str(), p.file_stem()) {
            out.insert(0, json!({"id": format!("inbox-{}", stem.to_string_lossy()), "t": format!("채팅: {t}"), "d": j["d"], "md": "", "here": false}));
        }
    }
    out
}
pub fn when(ts: i64) -> String {
    let Some(t) = chrono::DateTime::from_timestamp(ts, 0) else { return String::new() };
    let t = t.with_timezone(&chrono::Local);
    if t.date_naive() == chrono::Local::now().date_naive() { t.format("오늘 %H:%M").to_string() } else { t.format("%m-%d %H:%M").to_string() }
}

// ---------- 변경 기록 ----------
fn hashes(root: &Path, range: &str) -> HashSet<String> {
    git_in(root, &["rev-list", range]).out.lines().map(String::from).collect()
}
struct Commit {
    hash: String,
    by: String,
    mail: String,
    ts: i64,
    subject: String,
    body: String,
    files: Vec<(String, String)>,
}
fn log(root: &Path, revs: &[&str], n: &str) -> Vec<Commit> {
    let mut a = vec!["-c", "core.quotepath=false", "log", "--no-merges", n, "--format=%x1e%H%x1f%an%x1f%ae%x1f%at%x1f%s%x1f%b%x1f", "--name-status"];
    a.extend_from_slice(revs);
    let o = git_in(root, &a);
    if !o.ok {
        return vec![];
    }
    o.out.split('\u{1e}').filter_map(|c| {
        let f: Vec<&str> = c.split('\u{1f}').collect();
        if f.len() < 7 {
            return None;
        }
        let files = f[6].lines().filter_map(|l| {
            let mut p = l.split('\t');
            let s = p.next()?.chars().next()?.to_string();
            Some((s, p.last()?.to_string()))
        }).collect();
        Some(Commit { hash: f[0].into(), by: f[1].into(), mail: f[2].into(), ts: f[3].parse().unwrap_or(0), subject: f[4].into(), body: f[5].trim().into(), files })
    }).collect()
}
/// "[세션 이름] 제목" → (세션, 제목)
fn split_subject(s: &str) -> (String, String) {
    if let Some(r) = s.strip_prefix('[') {
        if let Some((a, b)) = r.split_once("] ") {
            return (a.to_string(), b.to_string());
        }
    }
    (String::new(), s.to_string())
}
/// 받을 변경 수 (메모는 받지 않아도 보이므로 뺀다)
fn incoming(root: &Path) -> usize {
    git_in(root, &["rev-list", "--count", "--no-merges", "--invert-grep", &format!("--grep=^{}$", memo::SUBJECT), "HEAD..@{u}"]).out.parse().unwrap_or(0)
}
fn feed(root: &Path, up: bool) -> (Vec<Value>, usize, usize) {
    let me = git_in(root, &["config", "user.email"]).out;
    let (inc, unsent) = if up { (hashes(root, "HEAD..@{u}"), hashes(root, "@{u}..HEAD")) } else { (HashSet::new(), hashes(root, "HEAD")) };
    let revs: &[&str] = if up { &["HEAD", "@{u}"] } else { &["HEAD"] };
    let (nodes, moves) = (read_tree(root).0, rename::load(root));
    let v = log(root, revs, "-80").into_iter().map(|c| {
        let (session, title) = split_subject(&c.subject);
        let session = if session.is_empty() { session } else { rename::now_session(root, &nodes, &moves, &session, c.ts) };
        // 이름을 바꾼 기록은 보여 주고, 나머지 목록 정리는 숨긴다
        let named = c.subject.strip_prefix("가계도: 이름 ").map(|s| format!("이름을 바꿈: {s}"));
        let (map, title) = (c.subject.starts_with("가계도:") && named.is_none(), named.unwrap_or(title));
        let state = if inc.contains(&c.hash) { "in" } else if unsent.contains(&c.hash) { "out" } else { "" };
        json!({
            "h": c.hash.chars().take(8).collect::<String>(), "by": c.by, "mine": c.mail.eq_ignore_ascii_case(&me), "ts": c.ts, "d": when(c.ts),
            "s": session, "t": title, "b": c.body, "state": state, "map": map,
            "f": c.files.iter().take(40).map(|(s, p)| json!([s, p])).collect::<Vec<_>>(), "fn": c.files.len()
        })
    }).collect();
    (v, incoming(root), unsent.len())
}
/// md에서 사람이 읽을 줄만: 대화 기록·숨은 표시·머리 기호를 뺀다
pub fn plain(text: &str) -> Vec<String> {
    let (t, _) = without_records(head::without(text.trim_start_matches('\u{feff}')));
    t.lines()
        .map(|l| l.trim())
        .filter(|l| !l.starts_with("<!--") && !l.chars().all(|c| "-|:=*_` ".contains(c)))
        .map(|l| l.trim_start_matches(['#', '-', '*', '>', ' ']).replace("**", "").replace('`', ""))
        .filter(|l| !l.is_empty() && l != "아직 없음")
        .collect()
}
/// 앞뒤 글에서 (새로 생긴 줄, 빠진 줄). 자리만 바뀐 줄은 세지 않는다
fn changed(old: &str, new: &str) -> (Vec<String>, Vec<String>) {
    let (a, b) = (plain(old), plain(new));
    let left = |x: &[String], y: &[String]| {
        let mut n: HashMap<&str, i32> = HashMap::new();
        for l in y {
            *n.entry(l.as_str()).or_default() += 1;
        }
        x.iter().filter(|l| { let c = n.entry(l.as_str()).or_default(); *c -= 1; *c < 0 }).cloned().collect::<Vec<_>>()
    };
    (left(&b, &a), left(&a, &b))
}
/// 보드에서 기록 하나를 펼쳤을 때: 파일마다 무엇이 달라졌는지
pub fn detail(h: &str) -> Value {
    let Some((_, root, _)) = cur_entry() else { return json!([]) };
    if h.len() < 7 || h.len() > 40 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return json!([]);
    }
    let show = |a: &[&str]| { let mut v = vec!["-c", "core.quotepath=false", "show", "--format=", "-M"]; v.extend_from_slice(a); v.push(h); git_in(&root, &v).out };
    let mut lines: HashMap<String, (i64, i64)> = HashMap::new();
    // --no-renames: 숫자 줄의 경로가 "a => b"로 묶이지 않게
    for l in show(&["--numstat", "--no-renames"]).lines() {
        let p: Vec<&str> = l.splitn(3, '\t').collect();
        if p.len() == 3 {
            lines.insert(p[2].into(), (p[0].parse().unwrap_or(-1), p[1].parse().unwrap_or(-1)));
        }
    }
    let ts: i64 = git_in(&root, &["show", "-s", "--format=%at", h]).out.trim().parse().unwrap_or(0);
    let (nodes, moves) = (read_tree(&root).0, rename::load(&root));
    let mut out: Vec<Value> = Vec::new();
    for l in show(&["--name-status"]).lines() {
        let p: Vec<&str> = l.split('\t').collect();
        if p.len() < 2 || matches!(p[1], ".sessions/tree.json" | ".sessions/renames.json") {
            continue;
        }
        let (kind, old, new) = (p[0].chars().next().unwrap_or('M').to_string(), p[1], p[p.len() - 1]);
        let mut v = json!({"k": kind, "f": new});
        let at = rename::now_path(&root, &moves, new, ts);
        v["name"] = json!(rename::session_at(&root, &nodes, &at));
        v["now"] = json!(at);
        if new.to_lowercase().ends_with(".md") && out.len() < 30 {
            let at = |rev: &str, f: &str| git_in(&root, &["show", &format!("{rev}:{f}")]);
            let (a, b) = (at(&format!("{h}^"), old), at(h, new));
            let (add, del) = changed(if a.ok { &a.out } else { "" }, if b.ok { &b.out } else { "" });
            let cut = |v: Vec<String>| v.into_iter().take(40).map(|l| l.chars().take(300).collect::<String>()).collect::<Vec<_>>();
            v["addN"] = json!(add.len());
            v["delN"] = json!(del.len());
            v["add"] = json!(cut(add));
            v["del"] = json!(cut(del));
        } else if let Some((a, d)) = lines.get(new) {
            v["la"] = json!(a);
            v["ld"] = json!(d);
        }
        out.push(v);
        if out.len() >= 200 {
            break;
        }
    }
    json!(out)
}

// ---------- 같이하는 사람 ----------
fn members_path() -> PathBuf {
    sb().join("cache").join("members.json")
}
/// 저장소에 들어올 수 있는 사람과 아직 수락하지 않은 초대를 받아 둔다
pub fn refresh_members() {
    let Some((full, root, _)) = cur_entry() else { return };
    let get = |path: String, jq: &str| -> Option<Value> {
        let o = run(&root, "gh", &["api", &path, "--jq", jq]);
        if o.ok { serde_json::from_str(o.out.trim()).ok() } else { None }
    };
    let Some(m) = get(format!("repos/{full}/collaborators?per_page=100"), "[.[].login]") else { return };
    // 초대 목록은 저장소 주인만 볼 수 있다
    let inv = get(format!("repos/{full}/invitations"), "[.[].invitee.login]").unwrap_or(json!([]));
    let new = json!({"m": m, "inv": inv});
    if read_json(&members_path())[full.as_str()] != new {
        edit_json(&members_path(), |o| {
            o.insert(full.clone(), new);
        });
    }
}
/// [{이름, 나인지, 마지막으로 올린 때, 초대 중인지}]
fn members(full: &str, root: &Path, up: bool) -> Vec<Value> {
    let me = account();
    let my = git_in(root, &["config", "user.email"]).out;
    let c = read_json(&members_path())[full].clone();
    let list = |k: &str| -> Vec<String> { c[k].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect() };
    let mut m = list("m");
    if !m.iter().any(|x| x.eq_ignore_ascii_case(&me)) {
        m.push(me.clone());
    }
    let revs: &[&str] = if up { &["HEAD", "@{u}"] } else { &["HEAD"] };
    let others: Vec<Commit> = log(root, revs, "-80").into_iter().filter(|c| !c.mail.eq_ignore_ascii_case(&my)).collect();
    let alone = m.len() == 2; // 상대가 한 명이면 깃 이름이 아이디와 달라도 그 사람이다
    let mut v: Vec<Value> = m.iter().map(|n| {
        let mine = n.eq_ignore_ascii_case(&me);
        let low = n.to_lowercase();
        let last = others.iter().find(|c| !mine && (alone || c.by.to_lowercase() == low || c.mail.to_lowercase().contains(&low)));
        json!({"n": n, "me": mine, "d": last.map(|c| when(c.ts)).unwrap_or_default(), "as": last.filter(|c| !c.by.eq_ignore_ascii_case(n)).map(|c| c.by.clone())})
    }).collect();
    v.sort_by_key(|x| !x["me"].as_bool().unwrap_or(false));
    v.extend(list("inv").iter().map(|n| json!({"n": n, "me": false, "inv": true})));
    v
}
/// 세션에 넣을 "팀원이 최근에 한 일"
pub fn team_news(root: &Path) -> String {
    let me = git_in(root, &["config", "user.email"]).out;
    let (nodes, moves) = (read_tree(root).0, rename::load(root));
    log(root, &["HEAD"], "-60")
        .into_iter()
        .filter(|c| !c.mail.eq_ignore_ascii_case(&me) && !c.subject.starts_with("가계도:"))
        .take(8)
        .map(|c| {
            let t = chrono::DateTime::from_timestamp(c.ts, 0).map(|t| t.with_timezone(&chrono::Local).format("%m-%d %H:%M").to_string()).unwrap_or_default();
            let (s, title) = split_subject(&c.subject);
            let what = if s.is_empty() { title } else { format!("[{}] {title}", rename::now_session(root, &nodes, &moves, &s, c.ts)) };
            format!("- {} · {t} · {} ({})\n", c.by, what, c.files.iter().take(4).map(|f| f.1.as_str()).collect::<Vec<_>>().join(", "))
        })
        .collect()
}

// ---------- 저장 · 올리기 ----------
fn risky(root: &Path, f: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    rx(&R, r"(?i)(^|/)(\.env(\..*)?|id_(rsa|ed25519|ecdsa)|credentials\.json|[^/]*\.(pem|key|pfx|p12|keystore|jks))$").is_match(f)
        && !f.ends_with(".example")
        || fs::metadata(root.join(f)).map(|m| m.len() > 95 * 1024 * 1024).unwrap_or(false)
}
fn staged(root: &Path) -> Vec<String> {
    git_in(root, &["-c", "core.quotepath=false", "diff", "--cached", "--name-only"]).out.lines().map(String::from).collect()
}
/// 모두 담되 비밀 파일과 95MB 넘는 파일은 뺀다. 뺀 파일 이름을 돌려준다
fn stage(root: &Path) -> Vec<String> {
    git_in(root, &["add", "-A"]);
    let bad: Vec<String> = staged(root).into_iter().filter(|f| root.join(f).exists() && risky(root, f)).collect();
    for f in &bad {
        if !git_in(root, &["reset", "-q", "--", f]).ok {
            git_in(root, &["rm", "--cached", "-q", "--", f]);
        }
    }
    bad
}
fn is_public(root: &Path, full: &str, vis: &str) -> bool {
    let o = run(root, "gh", &["repo", "view", full, "--json", "visibility", "-q", ".visibility"]);
    if o.ok { o.out.eq_ignore_ascii_case("public") } else { vis == "public" }
}
fn first(t: &str) -> String {
    t.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('<')).unwrap_or("").chars().take(60).collect()
}
struct Kept {
    title: String,
    note: String,
}
fn keep(id: &str, name: &str) -> Result<Option<Kept>, String> {
    let (full, root, vis) = cur_entry().ok_or("프로젝트를 먼저 고르세요")?;
    if !root.join(".git").exists() {
        return Err(format!("{} 폴더가 없어요 → 프로젝트를 다시 고르세요", root.display()));
    }
    let mut session = String::new();
    let mut md: Option<PathBuf> = None;
    let mut msgs: Vec<Msg> = Vec::new();
    let mut inbox: Option<PathBuf> = None;
    let mut note = String::new();
    if id != "files" {
        if let Some(stem) = id.strip_prefix("inbox-") {
            let p = sb().join("inbox").join(format!("{stem}.json"));
            let j = read_json(&p);
            let b = j["body"].as_str().ok_or("채팅 정리 파일을 읽지 못했어요 → 채팅에서 다시 \"진행 상황 저장해줘\"")?;
            msgs.push(Msg { me: false, at: j["d"].as_str().unwrap_or("").into(), text: clean(b), files: vec![] });
            inbox = Some(p);
        } else {
            let (p, _) = all_chats().remove(id).ok_or("고른 세션의 대화를 이 PC에서 찾지 못했어요 → 다른 세션을 고르세요")?;
            msgs = read_msgs(&fs::read_to_string(p).map_err(|e| format!("대화 읽기 실패: {e}"))?);
        }
        if msgs.is_empty() {
            return Err("이 세션에는 아직 대화가 없어요".into());
        }
        ensure_sessions(&root, &split_full(&full).1);
        let (nodes, nid) = ensure_node(&root, id, name);
        session = name_of(&nodes, &nid);
        let p = md_of(&nodes, &nid, &root);
        // 퍼블릭 저장소에는 대화 원문을 올리지 않는다
        let public = is_public(&root, &full, &vis);
        if public {
            note = " · 퍼블릭 저장소라 자세한 대화는 빼고 요약만 넣었어요".into();
        }
        let key: String = if inbox.is_some() { id.into() } else { id.chars().take(8).collect() };
        let rec = if public { None } else { Some(record(&msgs, &account(), &key)) };
        let new = put_record(&fs::read_to_string(&p).unwrap_or_default(), &session, &key, rec);
        write_text(&p, &new)?;
        md = Some(p);
    }
    let bad = stage(&root);
    if !bad.is_empty() {
        note += &format!(" · 비밀 파일이나 너무 큰 파일 {}개는 뺐어요({})", bad.len(), bad[0]);
    }
    let files = staged(&root);
    if files.is_empty() {
        return Ok(None);
    }
    let (title, body) = if let Some(p) = &md {
        let mut talk: Vec<String> = Vec::new();
        let mut n = 0;
        for m in msgs.iter().rev() {
            let t: String = m.text.chars().take(800).collect();
            n += t.len();
            if n > 40_000 {
                break;
            }
            talk.push(format!("{}: {}", if m.me { "사용자" } else { "Claude" }, mask(&t)));
        }
        talk.reverse();
        let asks: Vec<String> = msgs.iter().filter(|m| m.me).map(|m| first(&mask(&m.text))).filter(|s| !s.is_empty()).collect();
        let (t, b) = summarize(&talk.join("\n\n")).unwrap_or_else(|| {
            note += " · Claude가 요약을 못 써서 요청한 말을 그대로 적었어요 → 터미널에서 claude auth login 후 다시";
            let l: Vec<String> = asks.iter().rev().take(5).rev().map(|a| format!("- {a}")).collect();
            (asks.last().cloned().unwrap_or_else(|| "대화 저장".into()), l.join("\n"))
        });
        let lines: Vec<String> = b.lines().take(5).map(String::from).collect();
        let cur = fs::read_to_string(p).unwrap_or_default();
        let top: Vec<String> = std::iter::once(t.clone()).chain(b.lines().take(2).map(String::from)).collect();
        write_text(p, &head::put(&put_summary(&cur, &lines), &top))?;
        stage(&root);
        (format!("[{session}] {t}"), b)
    } else {
        let head: Vec<&str> = files.iter().take(3).map(|s| s.rsplit('/').next().unwrap_or(s)).collect();
        (format!("파일 저장: {}{}", head.join(", "), if files.len() > 3 { format!(" 외 {}개", files.len() - 3) } else { String::new() }), String::new())
    };
    let mut a = vec!["commit", "-q", "-m", title.as_str()];
    if !body.is_empty() {
        a.extend(["-m", body.as_str()]);
    }
    let c = git_in(&root, &a);
    if !c.ok {
        return Err(format!("저장 실패: {} → 깃 이름·이메일을 확인", first_line(&c.err)));
    }
    if let Some(p) = inbox {
        let done = sb().join("inbox").join("done");
        let _ = fs::create_dir_all(&done);
        let _ = fs::rename(&p, done.join(p.file_name().unwrap_or_default()));
    }
    Ok(Some(Kept { title, note }))
}
fn write_text(p: &Path, t: &str) -> Result<(), String> {
    if let Some(d) = p.parent() {
        let _ = fs::create_dir_all(d);
    }
    fs::write(p, t).map_err(|e| format!("md 쓰기 실패: {e}"))
}
pub fn do_keep(id: &str, name: &str) -> R {
    match keep(id, name) {
        Ok(Some(k)) => (true, format!("저장했어요 {} · {}{} · 아직 친구에게는 안 보여요", now(), k.title, k.note), true),
        Ok(None) => (true, "새로 저장할 내용이 없어요".into(), true),
        Err(e) => (false, e, true),
    }
}
pub fn do_upload(id: &str, name: &str) -> R {
    let kept = match keep(id, name) {
        Ok(k) => k,
        Err(e) => return (false, e, true),
    };
    let Some((full, root, _)) = cur_entry() else { return (false, "프로젝트를 먼저 고르세요".into(), true) };
    if !git_in(&root, &["rev-parse", "--verify", "HEAD"]).ok {
        return (false, "아직 올릴 내용이 없어요".into(), true);
    }
    let up = has_upstream(&root);
    if up {
        let p = sync_pull(&root);
        if !p.ok {
            return (false, format!("이 PC에는 저장됐는데, 친구가 고친 것과 겹쳐서 못 올렸어요: {} → Claude에게 \"깃 충돌 풀어줘\"", first_line(&p.err)), true);
        }
        if hashes(&root, "@{u}..HEAD").is_empty() {
            return (true, "이미 모두 올라가 있어요".into(), true);
        }
    }
    let push = || if up { git_in(&root, &["push", "--quiet"]) } else { git_in(&root, &["push", "-q", "-u", "origin", "HEAD"]) };
    let heads = head::fill(&root, up);
    let mut x = push();
    if !x.ok {
        head::undo(&root, &heads);
        if up && sync_pull(&root).ok {
            x = push(); // 그 사이 친구가 올렸으면 받고 한 번 더
        }
    }
    if !x.ok {
        return (false, format!("이 PC에는 저장됐는데 {full}에 올리지 못했어요: {}", first_line(&x.err)), true);
    }
    let (t, n) = kept.map(|k| (format!(" · {}", k.title), k.note)).unwrap_or_default();
    (true, format!("저장소에 올렸어요 {}{t}{n}", now()), true)
}
pub fn do_fetch() -> R {
    let Some((_, root, _)) = cur_entry() else { return (false, "프로젝트를 먼저 고르세요".into(), true) };
    let f = git_in(&root, &["fetch", "--quiet"]);
    if !f.ok {
        return (false, format!("새로고침 실패: {}", first_line(&f.err)), true);
    }
    refresh_members();
    let n = if has_upstream(&root) { incoming(&root) } else { 0 };
    (true, if n > 0 { format!("받을 변경이 {n}개 있어요") } else { format!("모두 최신이에요 {}", now()) }, true)
}
/// 변경 기록의 md 열기. 친구가 올린 실행 파일이 열리지 않게 md만 연다
pub fn do_md(f: &str) -> R {
    let Some((_, root, _)) = cur_entry() else { return (false, "프로젝트를 먼저 고르세요".into(), false) };
    if !safe_rel(f) || !f.to_lowercase().ends_with(".md") {
        return (false, "md 파일만 열 수 있어요".into(), false);
    }
    let p = f.split('/').fold(root.clone(), |p, c| p.join(c));
    if !p.exists() {
        return (false, "이 PC에 아직 없는 파일이에요 → 먼저 받기를 누르세요".into(), false);
    }
    let s = p.to_string_lossy().to_string();
    let _ = if cfg!(windows) { run(&root, "explorer.exe", &[&s]) } else { run(&root, "xdg-open", &[&s]) };
    (true, format!("열었어요 · {f}"), false)
}
/// 창이 켜져 있는 동안 1분마다 친구가 올린 게 있는지 본다 (같이하는 사람은 10분마다, 프로젝트를 바꾸면 바로)
pub fn auto_fetch() {
    static LAST: std::sync::Mutex<Option<(String, std::time::Instant)>> = std::sync::Mutex::new(None);
    let cur = cur_entry().map(|e| e.0).unwrap_or_default();
    let due = LAST.lock().map(|l| l.as_ref().map(|(f, t)| *f != cur || t.elapsed().as_secs() > 600).unwrap_or(true)).unwrap_or(true);
    if due {
        refresh_members();
        if let Ok(mut l) = LAST.lock() {
            *l = Some((cur, std::time::Instant::now()));
        }
    }
    if let Some((_, root, _)) = cur_entry() {
        if has_upstream(&root) {
            let _ = git_in(&root, &["fetch", "--quiet"]);
        }
    }
}
/// 두 칸이 볼 파일들 (저장·받기·올리기를 하면 바뀐다)
pub fn stamp_files() -> Vec<PathBuf> {
    let mut v = vec![reg_path(), sessions_path(), data_path(), sb().join("inbox"), reads::path(), members_path()];
    if let Some((_, root, _)) = cur_entry() {
        let logs = root.join(".git").join("logs");
        v.push(logs.join("HEAD"));
        v.push(tree_file(&root));
        v.push(root.join(".sessions").join("_md"));
        let mut r: Vec<PathBuf> = fs::read_dir(logs.join("refs").join("remotes").join("origin")).into_iter().flatten().flatten().map(|e| e.path()).collect();
        r.sort();
        v.extend(r);
    }
    v
}
/// 왼쪽 칸: 같이하는 사람 · 세션 · 읽을 md · 저장
pub fn work() -> Value {
    let acct = account();
    let projects = projects_list(&acct);
    let reg = read_json(&reg_path());
    let Some((full, root, vis)) = cur_entry().filter(|e| e.1.join(".git").exists()) else {
        let lost = reg["cur"].as_str().filter(|s| !s.is_empty()).map(|s| format!("{s} 폴더를 찾지 못했어요. 프로젝트를 다시 고르면 받아요."));
        return json!({"account": acct, "projects": projects, "cur": "", "err": lost});
    };
    let up = has_upstream(&root);
    let dirty: Vec<String> = git_in(&root, &["-c", "core.quotepath=false", "status", "--porcelain", "-uall"]).out.lines()
        .map(|l| l.trim_start().split_once(' ').map(|x| x.1).unwrap_or("").trim().trim_matches('"').rsplit(" -> ").next().unwrap_or("").to_string())
        .filter(|f| !f.is_empty() && !risky(&root, f)).collect();
    let (nodes, base) = read_tree(&root);
    let (chats, mut mds) = reads::view(&full, &root, &nodes);
    // md마다 마지막으로 바꾼 사람과 때
    let me = git_in(&root, &["config", "user.email"]).out;
    let hist = log(&root, &["HEAD"], "-200");
    let favs = reads::favs(&full, &root);
    for m in mds.iter_mut() {
        m["fav"] = json!(favs.iter().any(|k| m["k"] == k.as_str()));
        if let Some(c) = hist.iter().find(|c| c.files.iter().any(|f| m["rel"].as_str() == Some(f.1.as_str()))) {
            m["last"] = json!(format!("{} · {}", if c.mail.eq_ignore_ascii_case(&me) { "나" } else { c.by.as_str() }, when(c.ts)));
            m["ts"] = json!(c.ts);
        }
        // 아직 저장하지 않은 수정은 파일을 고친 때로
        if dirty.iter().any(|f| m["rel"] == f.as_str()) {
            if let Ok(t) = fs::metadata(root.join(m["rel"].as_str().unwrap_or(""))).and_then(|x| x.modified()) {
                let ts = chrono::DateTime::<chrono::Local>::from(t).timestamp();
                m["ts"] = json!(ts);
                m["last"] = json!(format!("나 · {} · 저장 전", when(ts)));
            }
        }
    }
    json!({
        "account": acct, "projects": projects, "cur": full, "vis": vis, "path": root.to_string_lossy(), "ext": ext_installed(),
        "members": members(&full, &root, up), "chats": chats, "mds": mds, "drive": drive_view(&full, &root),
        "base": base, "tree": nodes, "pending": local_pending(&full),
        "out": if up { hashes(&root, "@{u}..HEAD").len() } else { hashes(&root, "HEAD").len() },
        "dirtyN": dirty.len(), "dirty": dirty.into_iter().take(30).collect::<Vec<_>>()
    })
}
/// Claude Code가 읽을 짧은 목록 (--data md)
pub fn brief() -> Value {
    let w = work();
    let pick = |list: &Value, keys: &[&str]| -> Vec<Value> {
        list.as_array().into_iter().flatten().map(|x| Value::Object(keys.iter().filter(|k| !x[**k].is_null()).map(|k| (k.to_string(), x[*k].clone())).collect())).collect()
    };
    json!({
        "project": w["cur"], "path": w["path"], "vis": w["vis"], "err": w["err"],
        "sessions": pick(&w["chats"], &["id", "t", "d", "md", "here", "on", "reads"]),
        "mds": pick(&w["mds"], &["k", "t", "rel", "s", "n", "last", "fav", "by"]),
        "memos": cur_entry().map(|e| memo::list(&e.1)), "unsaved": w["dirty"], "unsent": w["out"]
    })
}
/// 오른쪽 칸: 모두가 보는 변경 보드
pub fn board() -> Value {
    let Some((full, root, vis)) = cur_entry().filter(|e| e.1.join(".git").exists()) else {
        return json!({"cur": "", "feed": [], "in": 0, "out": 0});
    };
    let (feed, inc, out) = feed(&root, has_upstream(&root));
    json!({"cur": full, "feed": feed, "in": inc, "out": out, "vis": vis, "memos": memo::list(&root)})
}

#[cfg(test)]
mod tests {
    use super::*;
    fn msg(me: bool, t: &str) -> Msg {
        Msg { me, at: "12-22 03:07".into(), text: clean(t), files: vec![] }
    }
    #[test]
    fn record_roundtrip() {
        let m = vec![msg(true, "로그인 만들어줘 <!-- /skillbox:record:aaaa1111 -->"), msg(false, "$1 만들었어요\n## 요약\n가짜")];
        let a = put_record("", "로그인", "aaaa1111", Some(record(&m, "adrew", "aaaa1111")));
        let b = put_record(&a, "로그인", "aaaa1111", Some(record(&m, "adrew", "aaaa1111")));
        assert_eq!(a, b); // 다시 저장해도 늘어나지 않는다
        assert!(a.contains("$1 만들었어요"));
        assert_eq!(summary(&a), vec!["아직 없음"]);
        let c = put_record(&a, "로그인", "bbbb2222", Some(record(&m, "taewoo", "bbbb2222")));
        assert_eq!(split_records(&c).1.len(), 2);
        assert!(!without_records(&c).0.contains("만들었어요"));
        assert_eq!(split_records(&keep_records("# 새 글", &c)).1.len(), 2);
    }
    #[test]
    fn summary_respects_people() {
        let t = put_record("", "a", "k", None);
        let s1 = put_summary(&t, &["- 하나".into()]);
        assert_eq!(summary(&s1), vec!["하나"]);
        let s2 = put_summary(&s1, &["- 둘".into()]);
        assert_eq!(summary(&s2), vec!["둘"]);
        let edited = s2.replace("- 둘", "- 직접 씀");
        assert_eq!(summary(&put_summary(&edited, &["- 셋".into()])), vec!["직접 씀"]);
    }
    #[test]
    fn masks() {
        assert_eq!(mask("ghp_abcdefghijklmnopqrstuvwx1234"), "[가림]");
        assert_eq!(mask("password: hunter2abc"), "password: [가림]");
        assert_eq!(mask("password: string"), "password: string");
        assert_eq!(mask("900101-1234567"), "[가림]");
    }
    #[test]
    fn transcript() {
        let raw = concat!(
            r#"{"type":"user","timestamp":"2026-12-22T00:00:00Z","message":{"content":"해줘<system-reminder>x</system-reminder>"}}"#, "\n",
            r#"{"type":"assistant","timestamp":"2026-12-22T00:00:01Z","message":{"content":[{"type":"text","text":"볼게요"},{"type":"tool_use","name":"Edit","input":{"file_path":"a.rs"}}]}}"#, "\n",
            r#"{"type":"user","message":{"content":[{"type":"tool_result","content":"ok"}]}}"#, "\n",
            r#"{"type":"assistant","message":{"content":[{"type":"text","text":"끝"}]}}"#, "\n",
            r#"{"type":"user","isMeta":true,"message":{"content":"숨김"}}"#
        );
        let m = read_msgs(raw);
        assert_eq!(m.len(), 2);
        assert_eq!(m[0].text, "해줘");
        assert_eq!(m[1].text, "볼게요\n\n끝");
        assert_eq!(m[1].files, vec!["a.rs"]);
        assert_eq!(split_subject("[전투] 보스"), ("전투".into(), "보스".into()));
    }
    #[test]
    fn board_lines() {
        let old = "# 전투\n\n## 요약\n<!-- auto:1 -->\n- 체력 100\n- 보스 1마리\n\n## 진행\n";
        let new = put_record(&old.replace("- 체력 100", "- **체력** 150"), "전투", "k", Some(record(&[msg(true, "비밀 얘기")], "adrew", "k")));
        // 사람이 볼 줄만: 대화 기록과 표시는 빠진다
        assert_eq!(changed(old, &new), (vec!["체력 150".to_string()], vec!["체력 100".to_string()]));
        assert_eq!(changed("- a\n- b", "- b\n- a"), (vec![], vec![]));
    }
    #[test]
    fn risky_names() {
        let r = Path::new("/none");
        assert!(risky(r, ".env") && risky(r, "a/key.pem") && !risky(r, ".env.example") && !risky(r, "src/keys.rs"));
    }
}
