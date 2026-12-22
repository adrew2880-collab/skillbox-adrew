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
fn mask(t: &str) -> String {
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
fn chats_view(root: &Path, nodes: &Nodes) -> Vec<Value> {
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
fn when(ts: i64) -> String {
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
fn feed(root: &Path, up: bool) -> (Vec<Value>, usize, usize) {
    let me = git_in(root, &["config", "user.email"]).out;
    let (inc, unsent) = if up { (hashes(root, "HEAD..@{u}"), hashes(root, "@{u}..HEAD")) } else { (HashSet::new(), hashes(root, "HEAD")) };
    let revs: &[&str] = if up { &["HEAD", "@{u}"] } else { &["HEAD"] };
    let v = log(root, revs, "-80").into_iter().map(|c| {
        let (session, title) = split_subject(&c.subject);
        let state = if inc.contains(&c.hash) { "in" } else if unsent.contains(&c.hash) { "out" } else { "" };
        json!({
            "h": c.hash.chars().take(8).collect::<String>(), "by": c.by, "mine": c.mail.eq_ignore_ascii_case(&me), "ts": c.ts, "d": when(c.ts),
            "s": session, "t": title, "b": c.body, "state": state, "map": c.subject.starts_with("가계도:"),
            "f": c.files.iter().take(40).map(|(s, p)| json!([s, p])).collect::<Vec<_>>(), "fn": c.files.len()
        })
    }).collect();
    (v, inc.len(), unsent.len())
}
/// 세션에 넣을 "팀원이 최근에 한 일"
pub fn team_news(root: &Path) -> String {
    let me = git_in(root, &["config", "user.email"]).out;
    log(root, &["HEAD"], "-60")
        .into_iter()
        .filter(|c| !c.mail.eq_ignore_ascii_case(&me) && !c.subject.starts_with("가계도:"))
        .take(8)
        .map(|c| {
            let t = chrono::DateTime::from_timestamp(c.ts, 0).map(|t| t.with_timezone(&chrono::Local).format("%m-%d %H:%M").to_string()).unwrap_or_default();
            format!("- {} · {t} · {} ({})\n", c.by, c.subject, c.files.iter().take(4).map(|f| f.1.as_str()).collect::<Vec<_>>().join(", "))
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
        // 가계도에 없던 세션이면 카드를 만든다
        let (mut nodes, _) = read_tree(&root);
        let nid = match nodes.iter().find(|(_, n)| n["sid"].as_str() == Some(id)) {
            Some((k, _)) => k.clone(),
            None => {
                let k = format!("n{}", hash_str(&format!("{id}{}", chrono::Local::now().timestamp_millis())));
                let ord = nodes.values().filter_map(|n| n["ord"].as_i64()).max().unwrap_or(0) + 1;
                let nm = fname(if name.trim().is_empty() { "새 세션" } else { name });
                nodes.insert(k.clone(), json!({"name": nm, "parent": "p", "head": true, "owner": account(), "sid": id, "ord": ord, "at": chrono::Local::now().format("%Y-%m-%d %H:%M").to_string()}));
                uniq_names(&mut nodes);
                write_json(&tree_file(&root), &json!({"version": 1, "nodes": nodes}));
                k
            }
        };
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
            let l: Vec<String> = asks.iter().rev().take(5).rev().map(|a| format!("- {a}")).collect();
            (asks.last().cloned().unwrap_or_else(|| "대화 저장".into()), l.join("\n"))
        });
        let lines: Vec<String> = b.lines().take(5).map(String::from).collect();
        let cur = fs::read_to_string(p).unwrap_or_default();
        write_text(p, &put_summary(&cur, &lines))?;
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
    let mut x = push();
    if !x.ok && up && sync_pull(&root).ok {
        x = push(); // 그 사이 친구가 올렸으면 받고 한 번 더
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
    let n = if has_upstream(&root) { hashes(&root, "HEAD..@{u}").len() } else { 0 };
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
/// 창이 켜져 있는 동안 1분마다 친구가 올린 게 있는지 본다
pub fn auto_fetch() {
    if let Some((_, root, _)) = cur_entry() {
        if has_upstream(&root) {
            let _ = git_in(&root, &["fetch", "--quiet"]);
        }
    }
}
/// 깃 칸이 볼 파일들 (저장·받기·올리기를 하면 바뀐다)
pub fn stamp_files() -> Vec<PathBuf> {
    let mut v = vec![reg_path(), sessions_path(), data_path(), sb().join("inbox")];
    if let Some((_, root, _)) = cur_entry() {
        let logs = root.join(".git").join("logs");
        v.push(logs.join("HEAD"));
        v.push(tree_file(&root));
        let mut r: Vec<PathBuf> = fs::read_dir(logs.join("refs").join("remotes").join("origin")).into_iter().flatten().flatten().map(|e| e.path()).collect();
        r.sort();
        v.extend(r);
    }
    v
}
pub fn view() -> Value {
    let acct = account();
    let projects = projects_list(&acct);
    let Some((full, root, vis)) = cur_entry().filter(|e| e.1.join(".git").exists()) else {
        return json!({"account": acct, "projects": projects, "cur": "", "chats": [], "feed": [], "in": 0, "out": 0, "dirty": []});
    };
    let up = has_upstream(&root);
    let (feed, inc, out) = feed(&root, up);
    let dirty: Vec<String> = git_in(&root, &["-c", "core.quotepath=false", "status", "--porcelain", "-uall"]).out.lines()
        .map(|l| l.trim_start().split_once(' ').map(|x| x.1).unwrap_or("").trim().trim_matches('"').rsplit(" -> ").next().unwrap_or("").to_string())
        .filter(|f| !f.is_empty() && !risky(&root, f)).collect();
    let (nodes, _) = read_tree(&root);
    json!({
        "account": acct, "projects": projects, "cur": full, "vis": vis, "path": root.to_string_lossy(),
        "chats": chats_view(&root, &nodes), "feed": feed, "in": inc, "out": out,
        "dirtyN": dirty.len(), "dirty": dirty.into_iter().take(30).collect::<Vec<_>>()
    })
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
    fn risky_names() {
        let r = Path::new("/none");
        assert!(risky(r, ".env") && risky(r, "a/key.pem") && !risky(r, ".env.example") && !risky(r, "src/keys.rs"));
    }
}
