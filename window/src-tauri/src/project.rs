// 프로젝트 칸 (adrew-project 스킬): 세션 가계도와 세션별 md
//
// 저장소 안 구조
//   .sessions/tree.json        가계도 (노드 id → 이름·부모·주인·세션 id·순서·카드 위치)
//   .sessions/PROJECT.md       프로젝트 요약 (모든 세션이 읽음)
//   .sessions/<헤드>.md         각 세션의 md는 "한 단계 위" 폴더에 저장된다
//   .sessions/<헤드>/<작업>.md
//   .sessions/<헤드>/<작업>/<세부 작업>.md
// 세션은 내 폴더 + 위쪽 폴더들 안의 md만 읽는다 (훅이 대화에 넣어 줌).
use super::*;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

type R = (bool, String, bool);

pub mod share;

// ---------- 경로 ----------
pub fn ext_dir() -> PathBuf {
    home().join(".claude").join("skills").join("adrew-project")
}
pub fn ext_installed() -> bool {
    ext_dir().join("SKILL.md").exists()
}
pub fn ext_html() -> String {
    fs::read_to_string(ext_dir().join("ui").join("project.html")).unwrap_or_default()
}
fn reg_path() -> PathBuf {
    sb().join("projects.json")
}
fn local_path() -> PathBuf {
    sb().join("cache").join("project.json")
}
fn sessions_path() -> PathBuf {
    sb().join("sessions.json")
}
fn injected_path() -> PathBuf {
    sb().join("cache").join("injected.json")
}
fn stash_path(sid: &str) -> PathBuf {
    sb().join("cache").join("unlinked").join(format!("{}.md", fname(sid)))
}
fn tree_file(root: &Path) -> PathBuf {
    root.join(".sessions").join("tree.json")
}
/// 창 도장(stamp)에 넣을 파일들
pub fn stamp_files() -> Vec<PathBuf> {
    let mut v = vec![reg_path(), local_path(), sessions_path(), ext_dir().join("ui").join("project.html")];
    if let Some((_, root, _)) = cur_entry() {
        v.push(tree_file(&root));
    }
    v
}

fn hash_str(s: &str) -> String {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    format!("{:016x}", h.finish())
}

/// 지금 고른 프로젝트: (아이디/이름, 로컬 폴더, 공개 범위)
fn cur_entry() -> Option<(String, PathBuf, String)> {
    let reg = read_json(&reg_path());
    let full = reg["cur"].as_str()?.to_string();
    let e = reg["list"].get(full.as_str())?;
    let p = PathBuf::from(e["path"].as_str()?);
    Some((full.clone(), p, e["vis"].as_str().unwrap_or("private").to_string()))
}
fn split_full(full: &str) -> (String, String) {
    let mut it = full.splitn(2, '/');
    (it.next().unwrap_or("").to_string(), it.next().unwrap_or("").to_string())
}

// ---------- 가계도 ----------
type Nodes = Map<String, Value>;

fn read_tree(root: &Path) -> (Nodes, String) {
    let raw = fs::read_to_string(tree_file(root)).unwrap_or_default();
    let v: Value = serde_json::from_str(raw.trim_start_matches('\u{feff}')).unwrap_or_else(|_| json!({}));
    (v["nodes"].as_object().cloned().unwrap_or_default(), hash_str(&raw))
}
/// 파일·폴더 이름으로 쓸 수 있게
fn fname(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if "\\/:*?\"<>|".contains(c) || c.is_control() { '_' } else { c })
        .collect();
    let s = s.trim().trim_end_matches('.').trim().to_string();
    if s.is_empty() { "세션".into() } else { s }
}
fn parent_of(nodes: &Nodes, id: &str) -> String {
    let p = nodes.get(id).and_then(|n| n["parent"].as_str()).unwrap_or("p");
    if p == "p" || nodes.contains_key(p) { p.to_string() } else { "p".to_string() }
}
fn name_of(nodes: &Nodes, id: &str) -> String {
    nodes.get(id).and_then(|n| n["name"].as_str()).unwrap_or("").to_string()
}
/// 노드의 폴더 (자식들의 md가 들어가는 곳)
fn dir_of(nodes: &Nodes, id: &str, root: &Path) -> PathBuf {
    let mut chain = Vec::new();
    let mut cur = id.to_string();
    while cur != "p" && chain.len() < 64 {
        chain.push(fname(&name_of(nodes, &cur)));
        cur = parent_of(nodes, &cur);
    }
    let mut p = root.join(".sessions");
    for c in chain.iter().rev() {
        p = p.join(c);
    }
    p
}
/// 노드의 md: 부모 폴더 안의 <이름>.md
fn md_of(nodes: &Nodes, id: &str, root: &Path) -> PathBuf {
    dir_of(nodes, &parent_of(nodes, id), root).join(format!("{}.md", fname(&name_of(nodes, id))))
}
fn kids(nodes: &Nodes, id: &str) -> Vec<String> {
    let mut k: Vec<(i64, String)> = nodes
        .iter()
        .filter(|(cid, _)| parent_of(nodes, cid) == id)
        .map(|(cid, n)| (n["ord"].as_i64().unwrap_or(0), cid.clone()))
        .collect();
    k.sort();
    k.into_iter().map(|x| x.1).collect()
}
/// 위쪽 세션들 (헤드부터, 프로젝트 제외)
fn ancestors(nodes: &Nodes, id: &str) -> Vec<String> {
    let mut a = Vec::new();
    let mut cur = parent_of(nodes, id);
    while cur != "p" && a.len() < 64 {
        a.push(cur.clone());
        cur = parent_of(nodes, &cur);
    }
    a.reverse();
    a
}
/// 형제끼리 이름이 겹치면 파일이 겹치므로 " (2)"를 붙인다
fn uniq_names(nodes: &mut Nodes) {
    let mut ids: Vec<String> = nodes.keys().cloned().collect();
    ids.sort_by_key(|i| nodes[i.as_str()]["ord"].as_i64().unwrap_or(0));
    let mut seen: HashSet<(String, String)> = HashSet::new();
    for id in ids {
        if is_card(&nodes[id.as_str()]) {
            continue;
        }
        let par = parent_of(nodes, &id);
        let base = name_of(nodes, &id);
        let base = if base.trim().is_empty() { "세션".to_string() } else { base };
        let mut nm = base.clone();
        let mut k = 1;
        while seen.contains(&(par.clone(), fname(&nm).to_lowercase())) {
            k += 1;
            nm = format!("{base} ({k})");
        }
        seen.insert((par.clone(), fname(&nm).to_lowercase()));
        if let Some(n) = nodes.get_mut(&id) {
            n["name"] = json!(nm);
            n["parent"] = json!(par);
        }
    }
}

// ---------- md 파일 카드 ----------
// 가계도에 세션처럼 붙이는 md 파일. {"type":"md","name":"기획.md","file":"docs/기획.md"}
// 파일은 옮기지 않고 자리만 가계도에 둔다. 그 md를 가진 세션과 그 아래 세션들이 내용을 읽는다.
fn is_md(n: &Value) -> bool {
    n["type"] == "md"
}
fn is_drive(n: &Value) -> bool {
    n["type"] == "drive"
}
/// 파일 카드(md·드라이브): 세션이 아니라서 폴더·md 파일을 갖지 않는다
fn is_card(n: &Value) -> bool {
    is_md(n) || is_drive(n)
}
fn safe_rel(p: &str) -> bool {
    !p.is_empty() && !p.starts_with('/') && !p.starts_with('\\') && !p.contains(':') && !p.split(['/', '\\']).any(|c| c == "..")
}
fn md_file(root: &Path, n: &Value) -> Option<PathBuf> {
    let f = n["file"].as_str()?;
    if !safe_rel(f) {
        return None;
    }
    Some(f.split('/').fold(root.to_path_buf(), |p, c| p.join(c)))
}
fn md_preview(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| l.trim().trim_start_matches('#').trim())
        .filter(|l| !l.is_empty())
        .take(3)
        .map(|l| l.chars().take(80).collect())
        .collect()
}
/// 프로젝트 안의 md 파일 목록 (가계도에 붙일 후보)
fn list_md(root: &Path) -> Vec<String> {
    fn walk(base: &Path, dir: &Path, depth: usize, out: &mut Vec<String>) {
        if depth > 4 || out.len() >= 60 {
            return;
        }
        let Ok(rd) = fs::read_dir(dir) else { return };
        let mut ents: Vec<_> = rd.flatten().collect();
        ents.sort_by_key(|e| e.file_name());
        for e in ents {
            let name = e.file_name().to_string_lossy().to_string();
            let p = e.path();
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                if [".git", "node_modules", "target", "Library", "Temp", "Logs", "obj", "bin"].contains(&name.as_str()) {
                    continue;
                }
                // 세션 md는 가계도가 관리하므로 빼고, 따로 만든 md(_md)만 보인다
                if p.strip_prefix(base).map(|r| r == Path::new(".sessions")).unwrap_or(false) {
                    walk(base, &p.join("_md"), depth + 1, out);
                    continue;
                }
                walk(base, &p, depth + 1, out);
            } else if name.to_lowercase().ends_with(".md") {
                if let Ok(r) = p.strip_prefix(base) {
                    out.push(r.to_string_lossy().replace('\\', "/"));
                }
            }
            if out.len() >= 60 {
                return;
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, 0, &mut out);
    out
}
fn tree_keys(nodes: &Nodes) -> HashSet<String> {
    nodes
        .values()
        .filter_map(|n| {
            if is_md(n) {
                n["file"].as_str().map(|f| format!("md:{f}"))
            } else if is_drive(n) {
                n["file"].as_str().map(|f| format!("drive:{f}"))
            } else {
                n["sid"].as_str().map(String::from)
            }
        })
        .collect()
}

fn md_template(name: &str) -> String {
    format!("# {name}\n\n## 요약\n- 아직 없음\n\n## 진행\n")
}
fn project_template(name: &str) -> String {
    format!("# {name}\n\n## 요약\n- 프로젝트 목표를 여기에 적어요 (모든 세션이 이 칸을 읽어요)\n\n## 로드맵\n")
}
/// md의 "## 요약" 칸 (최대 5줄)
fn summary(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut on = false;
    for l in text.lines() {
        let t = l.trim();
        if t.starts_with("## ") {
            if on {
                break;
            }
            on = t.trim_start_matches("## ").trim().starts_with("요약");
            continue;
        }
        if on && !t.is_empty() {
            out.push(t.trim_start_matches(['-', '*', ' ']).to_string());
            if out.len() >= 5 {
                break;
            }
        }
    }
    out
}
fn read_summary(p: &Path) -> Vec<String> {
    summary(&fs::read_to_string(p).unwrap_or_default())
}
fn ensure_sessions(root: &Path, name: &str) {
    let s = root.join(".sessions");
    let _ = fs::create_dir_all(&s);
    if !s.join("PROJECT.md").exists() {
        let _ = fs::write(s.join("PROJECT.md"), project_template(name));
    }
    if !tree_file(root).exists() {
        write_json(&tree_file(root), &json!({"version": 1, "nodes": {}}));
    }
}
fn remove_empty_dirs(dir: &Path, keep_root: bool) {
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                remove_empty_dirs(&e.path(), false);
            }
        }
    }
    if !keep_root {
        let _ = fs::remove_dir(dir); // 비어 있을 때만 지워진다
    }
}

// ---------- Claude Code 세션 기록 ----------
fn short_when(at: &str) -> String {
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    if at.starts_with(&today) {
        format!("오늘 {}", at.get(11..16).unwrap_or(""))
    } else {
        at.get(5..10).unwrap_or("").to_string()
    }
}
fn session_title(sid: &str, cwd: &str) -> String {
    let enc = encode_path(Path::new(cwd)).to_lowercase();
    if let Ok(rd) = fs::read_dir(home().join(".claude").join("projects")) {
        for d in rd.flatten() {
            if d.file_name().to_string_lossy().to_lowercase() == enc {
                let p = d.path().join(format!("{sid}.jsonl"));
                if p.exists() {
                    return chat_title(&p);
                }
            }
        }
    }
    String::new()
}
fn sessions() -> Vec<Value> {
    read_json(&sessions_path())["list"].as_array().cloned().unwrap_or_default()
}
fn session_view(s: &Value) -> Value {
    let sid = s["sid"].as_str().unwrap_or("");
    let at = s["at"].as_str().unwrap_or("");
    let mut t = session_title(sid, s["cwd"].as_str().unwrap_or(""));
    if t.is_empty() {
        t = format!("새 세션 {}", at.get(11..16).unwrap_or(""));
    }
    json!({"sid": sid, "name": t, "d": short_when(at)})
}
fn record_session(sid: &str, cwd: &str) {
    edit_json(&sessions_path(), |m| {
        let mut list = m.get("list").and_then(|v| v.as_array()).cloned().unwrap_or_default();
        list.retain(|x| x["sid"] != sid);
        list.insert(0, json!({"sid": sid, "cwd": cwd, "at": chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()}));
        list.truncate(40);
        m.insert("list".into(), json!(list));
    });
}
fn local_pending(full: &str) -> Vec<String> {
    let l = read_json(&local_path());
    if l["for"].as_str() != Some(full) {
        return vec![];
    }
    l["pending"].as_array().cloned().unwrap_or_default().iter().filter_map(|x| x.as_str().map(String::from)).collect()
}
fn set_pending(full: &str, list: &[String]) {
    write_json(&local_path(), &json!({"for": full, "pending": list}));
}

// ---------- 화면 데이터 ----------
fn projects_list(acct: &str) -> Vec<Value> {
    let acct = acct.to_string();
    let reg = read_json(&reg_path());
    let d = read_json(&data_path());
    // 프로젝트 목록: 여기서 열었던 것 + 내 저장소
    let mut projects: Vec<Value> = Vec::new();
    // 목록에서 지운 프로젝트는 빼고 보여 준다 (폴더·저장소는 그대로)
    let mut seen: HashSet<String> = reg["hidden"].as_array().cloned().unwrap_or_default().iter()
        .filter_map(|x| x.as_str().map(|s| s.to_lowercase())).collect();
    if let Some(m) = reg["list"].as_object() {
        for (full, e) in m {
            if seen.contains(&full.to_lowercase()) {
                continue;
            }
            let (o, n) = split_full(full);
            seen.insert(full.to_lowercase());
            projects.push(json!({"name": n, "owner": o, "vis": e["vis"].as_str().unwrap_or("private")}));
        }
    }
    for r in d["repos"].as_array().cloned().unwrap_or_default() {
        let n = r["n"].as_str().or_else(|| r.as_str()).unwrap_or("").to_string();
        let owner = r["o"].as_str().unwrap_or(&acct).to_string();
        if n.is_empty() || owner.is_empty() || seen.contains(&format!("{owner}/{n}").to_lowercase()) {
            continue;
        }
        projects.push(json!({"name": n, "owner": owner, "vis": r["v"].as_str().unwrap_or("private")}));
    }
    projects
}
pub fn load_project(big: bool) -> Value {
    let acct = account();
    let d = read_json(&data_path());
    let projects = projects_list(&acct);
    // 초대할 팀원 후보: 팀원 목록에서 나를 뺀 아이디
    let mut mates: Vec<String> = Vec::new();
    for g in d["team"].as_array().cloned().unwrap_or_default() {
        for m in g["m"].as_array().cloned().unwrap_or_default() {
            if let Some(n) = m["n"].as_str() {
                if n != acct && !n.is_empty() && !mates.iter().any(|x| x == n) {
                    mates.push(n.to_string());
                }
            }
        }
    }
    let empty = json!({"account": acct, "big": big, "projects": projects.clone(), "cur": "", "mates": mates.clone(), "err": ""});
    let Some((full, root, vis)) = cur_entry() else { return empty };
    let (owner, name) = split_full(&full);
    if !root.join(".git").exists() {
        let mut e = empty;
        e["err"] = json!(format!("{name} 폴더를 찾지 못했어요 → 프로젝트를 다시 고르면 받아요"));
        return e;
    }
    let (nodes, base) = read_tree(&root);
    let mut notes = Map::new();
    notes.insert("p".into(), json!(read_summary(&root.join(".sessions").join("PROJECT.md"))));
    for (id, n) in &nodes {
        let v = if is_drive(n) {
            vec!["구글 드라이브 파일".to_string()]
        } else if is_md(n) {
            md_preview(&md_file(&root, n).and_then(|p| fs::read_to_string(p).ok()).unwrap_or_default())
        } else {
            read_summary(&md_of(&nodes, id, &root))
        };
        notes.insert(id.clone(), json!(v));
    }
    let in_tree = tree_keys(&nodes);
    let pend_ids = local_pending(&full);
    let all = sessions();
    let by_sid: HashMap<String, Value> = all.iter().map(|s| (s["sid"].as_str().unwrap_or("").to_string(), s.clone())).collect();
    let pending: Vec<Value> = pend_ids
        .iter()
        .filter(|s| !in_tree.contains(*s))
        .map(|s| {
            if s.starts_with("chat:") {
                let t = chats().into_iter().find(|c| &c.0 == s).map(|c| c.1).unwrap_or_else(|| "채팅".into());
                return json!({"sid": s, "name": format!("채팅 · {t}"), "d": "일반 채팅"});
            }
            if let Some(f) = s.strip_prefix("drive:") {
                return json!({"sid": s, "name": f, "d": "드라이브", "drive": f});
            }
            if let Some(f) = s.strip_prefix("md:") {
                let nm = f.rsplit('/').next().unwrap_or(f);
                return json!({"sid": s, "name": nm, "d": "md 파일", "md": f});
            }
            by_sid.get(s).map(session_view).unwrap_or_else(|| json!({"sid": s, "name": "세션", "d": ""}))
        })
        .collect();
    let recent: Vec<Value> = all
        .iter()
        .filter(|s| {
            let sid = s["sid"].as_str().unwrap_or("");
            !sid.is_empty() && !in_tree.contains(sid) && !pend_ids.iter().any(|p| p == sid)
        })
        .map(session_view)
        // 진행 상황 요약기(claude -p)가 연 세션은 빼기
        .filter(|v| !v["name"].as_str().unwrap_or("").starts_with("Follow the instructions at the top"))
        .take(8)
        .collect();
    // /project 연결로 등록한 일반 채팅
    let mut recent = recent;
    for (sid, title, at) in chats() {
        if !in_tree.contains(&sid) && !pend_ids.iter().any(|p| p == &sid) {
            recent.insert(0, json!({"sid": sid, "name": format!("채팅 · {title}"), "d": short_when(&at)}));
        }
    }
    json!({
        "account": acct, "big": big, "projects": projects, "mates": mates, "err": "",
        "cur": name, "owner": owner, "vis": vis, "path": root.to_string_lossy(),
        "base": base, "tree": nodes, "notes": notes, "pending": pending, "recent": recent,
        "mdfiles": list_md(&root),
        "drive": drive_view(&full, &root)
    })
}

// ---------- 버튼 ----------
fn git_in(root: &Path, args: &[&str]) -> Out {
    run(root, "git", args)
}
fn has_upstream(root: &Path) -> bool {
    git_in(root, &["rev-parse", "--abbrev-ref", "@{u}"]).ok
}
/// 받기: 커밋 안 한 변경은 잠시 치워 뒀다가 되돌리고, 내 커밋은 원격 위에 다시 얹는다
fn sync_pull(root: &Path) -> Out {
    let o = git_in(root, &["pull", "--rebase", "--autostash", "--quiet"]);
    if !o.ok && (root.join(".git").join("rebase-merge").exists() || root.join(".git").join("rebase-apply").exists()) {
        let _ = git_in(root, &["rebase", "--abort"]);
    }
    o
}

/// 프로젝트 열기: 이 PC에 없으면 받는다(~/skillbox-projects/<이름>)
pub fn do_open(full: &str) -> R {
    let (owner, name) = split_full(full);
    let mut reg = read_json(&reg_path());
    if !reg.is_object() {
        reg = json!({});
    }
    if !reg["list"].is_object() {
        reg["list"] = json!({});
    }
    // 이미 연 적이 있으면 그 폴더
    let key = reg["list"].as_object().unwrap().keys().find(|k| k.eq_ignore_ascii_case(full)).cloned();
    let mut path: Option<PathBuf> = key
        .as_ref()
        .and_then(|k| reg["list"][k.as_str()]["path"].as_str().map(PathBuf::from))
        .filter(|p| p.join(".git").exists());
    // 지금 Claude Code 폴더가 그 저장소면 그 폴더
    if path.is_none() {
        if let Some((o, r)) = origin() {
            if o.eq_ignore_ascii_case(&owner) && r.eq_ignore_ascii_case(&name) {
                path = Some(project());
            }
        }
    }
    let mut msg_extra = String::new();
    if path.is_none() {
        let base = home().join("skillbox-projects");
        let _ = fs::create_dir_all(&base);
        let mut dest = base.join(&name);
        if dest.exists() && fs::read_dir(&dest).map(|mut r| r.next().is_some()).unwrap_or(false) {
            let same = run(&dest, "git", &["remote", "get-url", "origin"]).out.to_lowercase().contains(&full.to_lowercase());
            if !same {
                dest = base.join(format!("{name}-{owner}"));
            }
        }
        if !dest.join(".git").exists() {
            let ds = dest.to_string_lossy().to_string();
            let x = run(&base, "gh", &["repo", "clone", full, &ds]);
            if !x.ok {
                return (false, format!("{full} 받기 실패: {} → 아이디/이름과 초대 수락을 확인", first_line(&x.err)), false);
            }
            msg_extra = " · 이 PC에 받았어요".into();
        }
        path = Some(dest);
    }
    let root = path.unwrap();
    if has_upstream(&root) {
        let _ = sync_pull(&root);
    }
    ensure_sessions(&root, &name);
    // 공개 범위: 전에 적어 둔 것 → 저장소 목록 → 깃허브에 물어보기
    let mut vis = key.as_ref().and_then(|k| reg["list"][k.as_str()]["vis"].as_str().map(String::from)).unwrap_or_default();
    if vis.is_empty() {
        let d = read_json(&data_path());
        vis = d["repos"].as_array().cloned().unwrap_or_default().iter()
            .find(|r| r["n"].as_str().map(|n| n.eq_ignore_ascii_case(&name)).unwrap_or(false))
            .and_then(|r| r["v"].as_str().map(String::from))
            .unwrap_or_default();
    }
    if vis.is_empty() {
        let v = run(&root, "gh", &["repo", "view", full, "--json", "visibility", "-q", ".visibility"]);
        vis = if v.out.to_lowercase().contains("public") { "public".into() } else { "private".into() };
    }
    if let Some(k) = &key {
        if k != full {
            reg["list"].as_object_mut().unwrap().remove(k);
        }
    }
    reg["list"][full] = json!({"path": root.to_string_lossy(), "vis": vis});
    reg["cur"] = json!(full);
    if let Some(h) = reg["hidden"].as_array_mut() {
        h.retain(|x| !x.as_str().map(|s| s.eq_ignore_ascii_case(full)).unwrap_or(false));
    }
    write_json(&reg_path(), &reg);
    // 프로젝트가 바뀌면 대기 칸은 비운다 (세션은 ‘새 세션으로 추가’ 목록으로 돌아감)
    set_pending(full, &[]);
    (true, format!("{name} 프로젝트를 열었어요{msg_extra} · Code 탭 세션은 {} 에서 여세요", root.display()), true)
}

/// 새 프로젝트: 폴더 만들기 → 첫 커밋 → 깃허브 저장소 만들고 푸시 (친구 전용 = 프라이빗 + 초대)
pub fn do_new(name: &str, vis: &str, mates: &str) -> R {
    let acct = account();
    if acct.is_empty() {
        return (false, "깃허브 로그인이 필요해요 → PowerShell에서 gh auth login".into(), false);
    }
    let base = home().join("skillbox-projects");
    let dest = base.join(name);
    if dest.exists() && fs::read_dir(&dest).map(|mut r| r.next().is_some()).unwrap_or(false) {
        return (false, format!("{} 폴더가 이미 있어요 → 다른 이름으로", dest.display()), false);
    }
    let _ = fs::create_dir_all(&dest);
    ensure_sessions(&dest, name);
    let _ = fs::write(dest.join("README.md"), format!("# {name}\n\n세션 가계도와 세션별 md는 `.sessions/`에 있어요 (adrew-project).\n"));
    if !git_in(&dest, &["init", "-b", "main"]).ok && !git_in(&dest, &["init"]).ok {
        return (false, "git 시작 실패 → Git 설치 확인".into(), false);
    }
    git_in(&dest, &["add", "-A"]);
    let c = git_in(&dest, &["commit", "-m", &format!("프로젝트 시작: {name}")]);
    if !c.ok {
        return (false, format!("첫 커밋 실패: {} → 커밋 이름·이메일을 확인", first_line(&c.err)), false);
    }
    let flag = if vis == "public" { "--public" } else { "--private" };
    let ds = dest.to_string_lossy().to_string();
    let x = run(&dest, "gh", &["repo", "create", name, flag, "--source", &ds, "--remote", "origin", "--push"]);
    if !x.ok {
        return (false, format!("깃허브 저장소 만들기 실패: {}", first_line(&x.err)), false);
    }
    let mut invited = Vec::new();
    let mut failed = Vec::new();
    if vis == "friends" {
        for m in mates.split(',').map(str::trim).filter(|m| !m.is_empty()) {
            let p = format!("repos/{acct}/{name}/collaborators/{m}");
            if run(&dest, "gh", &["api", "-X", "PUT", &p, "-f", "permission=push"]).ok {
                invited.push(m.to_string());
            } else {
                failed.push(m.to_string());
            }
        }
    }
    let full = format!("{acct}/{name}");
    let mut reg = read_json(&reg_path());
    if !reg.is_object() {
        reg = json!({});
    }
    if !reg["list"].is_object() {
        reg["list"] = json!({});
    }
    reg["list"][full.as_str()] = json!({"path": ds, "vis": vis});
    reg["cur"] = json!(full);
    write_json(&reg_path(), &reg);
    set_pending(&full, &[]);
    refresh_repos();
    let ko = match vis { "public" => "퍼블릭", "friends" => "친구 전용", _ => "프라이빗" };
    let mut msg = format!("깃허브에 {name} ({ko}) 만들었어요");
    if !invited.is_empty() {
        msg += &format!(" · {} 초대", invited.join(", "));
    }
    if !failed.is_empty() {
        msg += &format!(" · ⚠ {} 초대 실패 → 아이디 확인", failed.join(", "));
    }
    (failed.is_empty(), msg, true)
}

/// 가계도 저장: 받기 → 팀원이 먼저 바꿨는지 확인 → md 파일 옮기기 → 커밋·푸시
pub fn do_save(base: &str, msg: &str, payload: &str) -> R {
    let Some((full, root, _)) = cur_entry() else {
        return (false, "프로젝트를 먼저 고르세요".into(), true);
    };
    if !root.join(".git").exists() {
        return (false, format!("{} 폴더가 없어요 → 프로젝트를 다시 고르세요", root.display()), true);
    }
    let v: Value = match serde_json::from_str(payload) {
        Ok(v) => v,
        Err(e) => return (false, format!("저장 실패: {e}"), true),
    };
    let mut new_nodes: Nodes = v["nodes"].as_object().cloned().unwrap_or_default();
    new_nodes.remove("p");
    uniq_names(&mut new_nodes);
    // md 카드: 경로가 이상하면 받지 않는다
    new_nodes.retain(|_, n| {
        if is_md(n) {
            n["file"].as_str().map(safe_rel).unwrap_or(false)
        } else if is_drive(n) {
            n["file"].as_str().map(drive_name_ok).unwrap_or(false)
        } else {
            true
        }
    });
    let in_tree = tree_keys(&new_nodes);
    let mut pending: Vec<String> = Vec::new();
    for s in v["pending"].as_array().cloned().unwrap_or_default() {
        if let Some(s) = s.as_str() {
            if !in_tree.contains(s) && !pending.iter().any(|p| p == s) {
                pending.push(s.to_string());
            }
        }
    }
    let label = msg.trim_start_matches("가계도: ").to_string();

    let (old_nodes, _) = read_tree(&root);
    if Value::Object(old_nodes.clone()) == Value::Object(new_nodes.clone()) {
        set_pending(&full, &pending);
        return (true, label, true); // 대기 칸만 바뀜: 깃허브는 그대로
    }
    let up = has_upstream(&root);
    if up {
        let p = sync_pull(&root);
        if !p.ok {
            return (false, format!("깃허브와 합치다 겹치는 곳이 생겼어요: {} → 이 폴더에서 충돌을 정리한 뒤 ↻", first_line(&p.err)), true);
        }
    }
    let (old_nodes, h) = read_tree(&root);
    if h != base {
        return (false, "팀원이 가계도를 바꿨어요 → 새로 그렸어요, 한 번 더 해 주세요".into(), true);
    }
    let (_, pname) = split_full(&full);
    ensure_sessions(&root, &pname);

    // 지금 md 내용을 모두 읽어 둔다
    let mut content: HashMap<String, String> = HashMap::new();
    for (id, n) in &old_nodes {
        if is_card(n) {
            continue;
        }
        if let Ok(t) = fs::read_to_string(md_of(&old_nodes, id, &root)) {
            content.insert(id.clone(), t);
        }
    }
    // 대기 칸으로 간 세션의 md는 이 PC에 보관 (다시 연결하면 이어서 씀)
    for (id, n) in &old_nodes {
        if new_nodes.contains_key(id) {
            continue;
        }
        if let (Some(sid), Some(t)) = (n["sid"].as_str(), content.get(id)) {
            if pending.iter().any(|p| p == sid) {
                let sp = stash_path(sid);
                let _ = fs::create_dir_all(sp.parent().unwrap());
                let _ = fs::write(sp, t);
            }
        }
    }
    // 세션 md만 옮긴다 (md 파일 카드는 파일 자리를 그대로 둔다)
    let old_paths: HashMap<String, PathBuf> = old_nodes.iter().filter(|(_, n)| !is_card(n)).map(|(id, _)| (id.clone(), md_of(&old_nodes, id, &root))).collect();
    let new_paths: HashMap<String, PathBuf> = new_nodes.iter().filter(|(_, n)| !is_card(n)).map(|(id, _)| (id.clone(), md_of(&new_nodes, id, &root))).collect();
    if old_paths != new_paths {
        for p in old_paths.values() {
            let _ = fs::remove_file(p);
        }
        remove_empty_dirs(&root.join(".sessions"), true);
        for (id, p) in &new_paths {
            let sid = new_nodes[id.as_str()]["sid"].as_str().unwrap_or("").to_string();
            let text = content.get(id).cloned().or_else(|| {
                if sid.is_empty() {
                    return None;
                }
                let sp = stash_path(&sid);
                let t = fs::read_to_string(&sp).ok();
                let _ = fs::remove_file(&sp);
                t
            });
            let text = text.unwrap_or_else(|| md_template(&name_of(&new_nodes, id)));
            if let Some(d) = p.parent() {
                let _ = fs::create_dir_all(d);
            }
            if let Err(e) = fs::write(p, text) {
                return (false, format!("md 쓰기 실패: {e}"), true);
            }
        }
    }
    // 새로 만든 md 카드(.sessions/_md/)는 파일이 없으면 만든다
    for n in new_nodes.values().filter(|n| is_md(n)) {
        if let (Some(p), Some(f)) = (md_file(&root, n), n["file"].as_str()) {
            if f.starts_with(".sessions/_md/") && !p.exists() {
                if let Some(d) = p.parent() {
                    let _ = fs::create_dir_all(d);
                }
                let _ = fs::write(&p, format!("# {}\n\n", f.rsplit('/').next().unwrap_or(f).trim_end_matches(".md")));
            }
        }
    }
    write_json(&tree_file(&root), &json!({"version": 1, "nodes": new_nodes}));
    set_pending(&full, &pending);
    git_in(&root, &["add", "-A", "--", ".sessions"]);
    if git_in(&root, &["diff", "--cached", "--quiet", "--", ".sessions"]).ok {
        return (true, label, true);
    }
    // .sessions 안만 커밋한다 (작업 폴더의 다른 변경은 건드리지 않음)
    let c = git_in(&root, &["commit", "-m", msg, "--", ".sessions"]);
    if !c.ok {
        return (false, format!("커밋 실패: {} → 커밋 이름·이메일을 확인", first_line(&c.err)), true);
    }
    let mut ps = if up { git_in(&root, &["push", "--quiet"]) } else { git_in(&root, &["push", "-u", "origin", "HEAD"]) };
    if !ps.ok && up {
        // 그 사이 팀원이 올렸으면 한 번 더 받고 다시 올린다
        if sync_pull(&root).ok {
            ps = git_in(&root, &["push", "--quiet"]);
        }
    }
    if ps.ok {
        (true, format!("{label} · 깃허브 반영 {}", now()), true)
    } else {
        (false, format!("커밋은 했는데 푸시 실패: {} → ↻ 후 다시", first_line(&ps.err)), true)
    }
}

/// 프로젝트 목록에서 빼기 (PC 폴더와 깃허브 저장소는 지우지 않는다)
pub fn do_hide(full: &str) -> R {
    let (_, name) = split_full(full);
    let mut reg = read_json(&reg_path());
    if !reg.is_object() {
        reg = json!({});
    }
    let mut path = String::new();
    if let Some(m) = reg["list"].as_object_mut() {
        if let Some(k) = m.keys().find(|k| k.eq_ignore_ascii_case(full)).cloned() {
            path = m[k.as_str()]["path"].as_str().unwrap_or("").to_string();
            m.remove(&k);
        }
    }
    if reg["cur"].as_str().map(|c| c.eq_ignore_ascii_case(full)).unwrap_or(false) {
        reg.as_object_mut().unwrap().remove("cur");
        set_pending("", &[]);
    }
    if !reg["hidden"].is_array() {
        reg["hidden"] = json!([]);
    }
    let h = reg["hidden"].as_array_mut().unwrap();
    if !h.iter().any(|x| x.as_str().map(|s| s.eq_ignore_ascii_case(full)).unwrap_or(false)) {
        h.push(json!(full));
    }
    write_json(&reg_path(), &reg);
    let keep = if path.is_empty() { String::new() } else { format!(" · 폴더는 그대로 ({path})") };
    (true, format!("{name}을(를) 프로젝트 목록에서 뺐어요{keep}"), true)
}

/// 창이 켜질 때 한 번: 깃허브의 adrew-project 스킬이 바뀌었으면 받아서 바꾼다
pub fn auto_update_ext() {
    if !ext_installed() {
        return;
    }
    let api = format!("repos/{SKILL_REPO}/contents/skills/adrew-project");
    let o = run(&home(), "gh", &["api", &api, "-q", "[.[].sha]|join(\",\")"]);
    if !o.ok || o.out.is_empty() {
        return;
    }
    let mark = ext_dir().join(".sha");
    if fs::read_to_string(&mark).map(|s| s.trim() == o.out.trim()).unwrap_or(false) {
        return;
    }
    if sparse_copy(SKILL_REPO, "skills/adrew-project", &ext_dir()).is_ok() {
        let _ = fs::write(mark, o.out.trim());
    }
}

/// 깔린 플러그인 버전 (~/.claude/plugins/installed_plugins.json)
fn installed_version(inst: &Value, key: &str) -> Option<String> {
    let e = inst["plugins"].get(key).or_else(|| inst.get(key))?;
    let first = if let Some(a) = e.as_array() { a.first()?.clone() } else { e.clone() };
    first["version"].as_str().map(String::from)
}

/// 창이 켜질 때 한 번: 깃허브의 플러그인 버전이 더 새로우면 claude 명령으로 받는다.
/// (직접 만든 마켓플레이스는 Claude Code가 기본으로 자동 업데이트하지 않는다)
pub fn auto_update_plugins() {
    let inst = read_json(&home().join(".claude").join("plugins").join("installed_plugins.json"));
    let targets = [
        ("skillbox-git", "mod/skillbox-git/.claude-plugin/plugin.json"),
        ("codex-duo-pack", ".claude-plugin/plugin.json"),
    ];
    let mut todo = Vec::new();
    for (name, path) in targets {
        let key = format!("{name}@adrew-codex-duo");
        let Some(have) = installed_version(&inst, &key) else { continue };
        let api = format!("repos/{SKILL_REPO}/contents/{path}");
        let o = run(&home(), "gh", &["api", &api, "-H", "Accept: application/vnd.github.raw"]);
        let want = serde_json::from_str::<Value>(&o.out).ok().and_then(|v| v["version"].as_str().map(String::from));
        if let Some(w) = want {
            if w != have {
                todo.push((key, w));
            }
        }
    }
    if todo.is_empty() {
        return;
    }
    let Some((prog, pre)) = claude_cmd() else { return };
    let runc = |extra: &[&str]| -> bool {
        let mut a: Vec<String> = pre.clone();
        a.extend(extra.iter().map(|s| s.to_string()));
        let r: Vec<&str> = a.iter().map(|s| s.as_str()).collect();
        let mut c = cmd(&home(), &prog, &r);
        c.env("CLAUDE_CODE_PLUGIN_GIT_TIMEOUT_MS", "300000").env("CLAUDE_CODE_PLUGIN_PREFER_HTTPS", "1");
        c.output().map(|o| o.status.success()).unwrap_or(false)
    };
    if !runc(&["plugin", "marketplace", "update", "adrew-codex-duo"]) {
        return;
    }
    let done: Vec<String> = todo
        .iter()
        .filter(|(k, _)| runc(&["plugin", "update", k]))
        .map(|(k, v)| format!("{} {v}", k.split('@').next().unwrap_or(k)))
        .collect();
    if !done.is_empty() {
        edit_json(&data_path(), |m| {
            m.insert("notice".into(), json!(format!("플러그인 새 버전을 받았어요 ({}) → Claude 앱을 다시 켜면 적용돼요", done.join(", "))));
        });
    }
}

pub fn do_pull() -> R {
    let Some((_, root, _)) = cur_entry() else {
        return (false, "프로젝트를 먼저 고르세요".into(), false);
    };
    if !has_upstream(&root) {
        return (true, "아직 깃허브에 올린 적이 없어요".into(), true);
    }
    let p = sync_pull(&root);
    if p.ok {
        (true, format!("받기 완료 {}", now()), true)
    } else {
        (false, format!("깃허브와 합치다 겹치는 곳이 생겼어요: {} → 이 폴더에서 충돌을 정리한 뒤 다시", first_line(&p.err)), true)
    }
}

/// md 열기 (기본 앱으로)
pub fn do_note(id: &str) -> R {
    let Some((full, root, _)) = cur_entry() else {
        return (false, "프로젝트를 먼저 고르세요".into(), false);
    };
    let (nodes, _) = read_tree(&root);
    let p = if id == "p" {
        root.join(".sessions").join("PROJECT.md")
    } else if nodes.get(id).map(is_md).unwrap_or(false) {
        match md_file(&root, &nodes[id]) {
            Some(p) => p,
            None => return (false, "md 경로가 이상해요".into(), false),
        }
    } else if nodes.contains_key(id) {
        md_of(&nodes, id, &root)
    } else {
        return (false, "그 세션을 찾지 못했어요 → ↻".into(), true);
    };
    if !p.exists() {
        let (_, n) = split_full(&full);
        if let Some(d) = p.parent() {
            let _ = fs::create_dir_all(d);
        }
        let _ = fs::write(&p, if id == "p" { project_template(&n) } else { md_template(&name_of(&nodes, id)) });
    }
    let ps = p.to_string_lossy().to_string();
    let o = if cfg!(windows) { run(&root, "explorer.exe", &[&ps]) } else { run(&root, "xdg-open", &[&ps]) };
    // explorer.exe는 성공해도 1을 돌려줄 때가 있다
    let _ = o;
    (true, format!("열었어요 · {}", p.strip_prefix(&root).unwrap_or(&p).display()), false)
}

// ---------- 훅: 세션에 직계 md 넣기 ----------
/// 이 세션이 연결된 노드를 찾아 넣을 글을 만든다: (글, 다시 넣을지 판단할 열쇠)
/// 세션 id(Code 탭) 또는 "chat:<id>"(일반 채팅)가 붙은 노드 찾기: (프로젝트 이름, 폴더, 가계도, 노드 id)
fn find_node(sid: &str) -> Option<(String, PathBuf, Nodes, String)> {
    let reg = read_json(&reg_path());
    for (full, e) in reg["list"].as_object()? {
        let Some(path) = e["path"].as_str() else { continue };
        let root = PathBuf::from(path);
        let (nodes, _) = read_tree(&root);
        if let Some(id) = nodes.iter().find(|(_, n)| n["sid"].as_str() == Some(sid)).map(|(k, _)| k.clone()) {
            return Some((split_full(full).1, root, nodes, id));
        }
    }
    None
}
fn context_for(sid: &str) -> Option<(String, String)> {
    let (pname, root, nodes, id) = find_node(sid)?;
    // ‘연동하기’를 누르기 전에는 넣지 않는다
    if nodes[id.as_str()]["synced"] == json!(false) {
        return None;
    }
    Some(build_context(&pname, &root, &nodes, &id))
}
/// 세션이 읽을 글: (글, 다시 넣을지 판단할 열쇠)
fn build_context(pname: &str, root: &Path, nodes: &Nodes, id: &str) -> (String, String) {
    let (pname, root, nodes, id) = (pname.to_string(), root.to_path_buf(), nodes.clone(), id.to_string());
    {
        let name = name_of(&nodes, &id);
        let anc = ancestors(&nodes, &id);
        let mine = md_of(&nodes, &id, &root);
        let mut loc: Vec<String> = vec![pname.clone()];
        loc.extend(anc.iter().map(|a| name_of(&nodes, a)));
        loc.push(name.clone());
        let mut t = format!(
            "[adrew-project] 이 대화는 프로젝트 '{pname}'의 '{name}' 세션이에요.\n위치: {}\n내 md: {}\n코드 폴더: {}\n\
             규칙: 작업을 끝내거나 중요한 걸 정하면 내 md의 '## 요약'(5줄 이내)과 '## 진행'만 고쳐요. \
             다른 세션의 md는 고치지 않아요. 다른 세션에서 무슨 말이 오갔는지 알아야 하면, 아래에 적힌 그 세션 md의 '## 자세한 기록'에서 필요한 부분만 검색해서 읽어요 (길어서 통째로 읽지 않기). '## 자세한 기록'은 skillbox 창이 쓰니 고치지 않아요.\n",
            loc.join(" › "),
            mine.display(),
            root.display()
        );
        let place = |i: &str| { let p = md_of(&nodes, i, &root); p.strip_prefix(&root).unwrap_or(&p).to_string_lossy().replace('\\', "/") };
        let one = |i: &str| format!("{} (md: {})", read_summary(&md_of(&nodes, i, &root)).into_iter().next().unwrap_or_else(|| "(요약 없음)".into()), place(i));
        let ps = read_summary(&root.join(".sessions").join("PROJECT.md"));
        if !ps.is_empty() {
            t += "\n## 프로젝트 요약\n";
            for l in ps {
                t += &format!("- {l}\n");
            }
        }
        let news = share::team_news(&root);
        if !news.is_empty() {
            t += "\n## 팀원이 최근에 한 일\n";
            t += &news;
        }
        if !anc.is_empty() {
            t += "\n## 위 세션 요약\n";
            for a in &anc {
                t += &format!("### {} (md: {})\n", name_of(&nodes, a), place(a));
                for l in read_summary(&md_of(&nodes, a, &root)) {
                    t += &format!("- {l}\n");
                }
            }
        }
        // 같은 층: 내 폴더 위쪽 폴더들 안에 있는, 조상이 아닌 세션 (형제·조상의 형제)
        let anc_set: HashSet<&String> = anc.iter().collect();
        let mut folders: Vec<String> = vec!["p".into()];
        folders.extend(anc.iter().cloned());
        let mut side = String::new();
        for f in &folders {
            for k in kids(&nodes, f) {
                if k != id && !anc_set.contains(&k) && !is_card(&nodes[k.as_str()]) {
                    side += &format!("- {}: {}\n", name_of(&nodes, &k), one(&k));
                }
            }
        }
        if !side.is_empty() {
            t += "\n## 같은 층 세션 (한 줄)\n";
            t += &side;
        }
        // 붙어 있는 md 파일: 내 위쪽 세션들과 나에게 붙은 것만, 내용 전체(길면 앞부분)
        let mut mds = String::new();
        let mut owners: Vec<String> = folders.clone();
        owners.push(id.clone());
        // md 카드는 붙은 세션(parent)과 '함께 읽기'(also)로 더한 세션들이 읽는다
        let mut md_keys: Vec<String> = Vec::new();
        for f in &owners {
            for k in kids(&nodes, f) {
                if is_md(&nodes[k.as_str()]) && !md_keys.contains(&k) {
                    md_keys.push(k);
                }
            }
        }
        for (k, n) in nodes.iter() {
            let also = n["also"].as_array().map(|a| a.iter().any(|x| x.as_str().map(|x| owners.iter().any(|o| o == x)).unwrap_or(false))).unwrap_or(false);
            if is_md(n) && also && !md_keys.contains(k) {
                md_keys.push(k.clone());
            }
        }
        {
            for k in md_keys {
                let n = &nodes[k.as_str()];
                let body = md_file(&root, n).and_then(|p| fs::read_to_string(p).ok()).unwrap_or_default();
                let cut: String = body.chars().take(6000).collect();
                mds += &format!("### {} ({})\n{}\n", name_of(&nodes, &k), n["file"].as_str().unwrap_or(""), cut);
                if body.chars().count() > 6000 {
                    mds += "(길어서 앞부분만. 필요하면 파일을 직접 읽어요)\n";
                }
            }
        }
        if !mds.is_empty() {
            t += "\n## 연결된 md 파일\n";
            t += &mds;
        }
        // 붙어 있는 드라이브 파일: 이름과 위치만 (그림은 필요할 때 열어 봄)
        let mut dr = String::new();
        for f in &owners {
            for k in kids(&nodes, f) {
                let n = &nodes[k.as_str()];
                if !is_drive(n) {
                    continue;
                }
                let file = n["file"].as_str().unwrap_or("");
                let local = drive_local(&root).join(file);
                let link = n["drive_id"].as_str().map(|i| format!(" · 드라이브: https://drive.google.com/file/d/{i}/view")).unwrap_or_default();
                dr += &format!("- {file} — 로컬: {}{}{link}\n", local.display(), if local.exists() { "" } else { " (아직 안 받음: skillbox 창 드라이브 칸에서 ⬇)" });
            }
        }
        if !dr.is_empty() {
            t += "\n## 연결된 드라이브 파일 (그림·큰 파일, 깃허브 대신 구글 드라이브)\n";
            t += &dr;
        }
        let ch: Vec<String> = kids(&nodes, &id).into_iter().filter(|k| !is_card(&nodes[k.as_str()])).collect();
        if !ch.is_empty() {
            t += "\n## 아래 세션 (한 줄)\n";
            for k in ch {
                t += &format!("- {}: {}\n", name_of(&nodes, &k), one(&k));
            }
        }
        let key = hash_str(&t); // 내 md는 열쇠에서 뺀다: 내가 고친 걸 다시 넣지 않게
        let own = fs::read_to_string(&mine).unwrap_or_else(|_| md_template(&name));
        let (own, more) = share::without_records(&own);
        t += "\n## 내 md 전체\n";
        t += &own;
        if more {
            t += "\n(이 아래 '## 자세한 기록'에 지난 대화 전체가 있어요. 필요할 때만 검색해서 읽어요)\n";
        }
        (t, key)
    }
}

// ---------- 일반 채팅 (/project 명령) ----------
// 일반 채팅은 PC의 ~/.skillbox 폴더만 연결하면 된다. 창이 뒤에서 대신 읽고 쓴다.
//   chats/<id>.json        /project 연결: 채팅 등록 → ‘새 세션으로 추가’ 목록에 "채팅 · 제목"
//   context/<id>.md        창이 만들어 둠: /project 이어하기 때 채팅이 읽는 글
//   chat-out/<id>.md       /project 저장: 채팅이 쓴 새 md → 창이 그 세션 md에 넣고 커밋·푸시
//   chat-out/<id>.result   창이 남기는 결과 한 줄
fn chats_dir() -> PathBuf {
    sb().join("chats")
}
fn chat_id_ok(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}
/// 등록된 일반 채팅: (sid "chat:<id>", 제목, 시각)
fn chats() -> Vec<(String, String, String)> {
    let mut v: Vec<(String, String, String)> = Vec::new();
    if let Ok(rd) = fs::read_dir(chats_dir()) {
        for e in rd.flatten() {
            let j = read_json(&e.path());
            let id = j["id"].as_str().unwrap_or("").to_string();
            if !chat_id_ok(&id) {
                continue;
            }
            v.push((format!("chat:{id}"), j["title"].as_str().unwrap_or("채팅").to_string(), j["at"].as_str().unwrap_or("").to_string()));
        }
    }
    v.sort_by(|a, b| b.2.cmp(&a.2));
    v
}
/// 창이 10초마다: 채팅용 글 만들기 + 채팅이 보낸 md 넣기
pub fn chat_sync() {
    let cdir = sb().join("context");
    let _ = fs::create_dir_all(&cdir);
    for (sid, _, _) in chats() {
        let id = sid.trim_start_matches("chat:").to_string();
        let path = cdir.join(format!("{id}.md"));
        let text = match find_node(&sid) {
            None => "[adrew-project] 이 채팅은 아직 가계도에 연결되지 않았어요. skillbox 창 프로젝트 칸 → ‘새 세션으로 추가’에서 이 채팅을 골라 부모 세션에 붙이고 ‘연동하기’를 누르세요.\n".to_string(),
            Some((_, _, nodes, nid)) if nodes[nid.as_str()]["synced"] == json!(false) => {
                "[adrew-project] 가계도에 연결됐지만 아직 연동 전이에요. skillbox 창에서 이 채팅 카드 옆 ‘연동하기’를 누르세요.\n".to_string()
            }
            Some((pname, root, nodes, nid)) => {
                let (t, _) = build_context(&pname, &root, &nodes, &nid);
                t + "\n---\n일반 채팅에서는 md 파일을 직접 고치지 않고 `/project 저장`으로 보내요 (창이 넣고 커밋해요).\n"
            }
        };
        if fs::read_to_string(&path).map(|o| o != text).unwrap_or(true) {
            let _ = fs::write(&path, &text);
        }
    }
    // /project 저장으로 온 md
    let odir = sb().join("chat-out");
    let Ok(rd) = fs::read_dir(&odir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().map(|x| x != "md").unwrap_or(true) {
            continue;
        }
        let id = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let res = p.with_extension("result");
        let mut body = fs::read_to_string(&p).unwrap_or_default();
        let _ = fs::remove_file(&p);
        let out = if !chat_id_ok(&id) || body.trim().is_empty() {
            "⚠ 내용이 비었거나 채팅 ID가 이상해요".to_string()
        } else {
            match find_node(&format!("chat:{id}")) {
                None => "⚠ 이 채팅이 가계도에 없어요 → 창에서 먼저 연결하세요".to_string(),
                Some((_, root, nodes, nid)) => {
                    let mdp = md_of(&nodes, &nid, &root);
                    if let Some(d) = mdp.parent() {
                        let _ = fs::create_dir_all(d);
                    }
                    body = share::keep_records(&body, &fs::read_to_string(&mdp).unwrap_or_default());
                    if fs::write(&mdp, &body).is_err() {
                        "⚠ md 쓰기 실패".to_string()
                    } else {
                        let name = name_of(&nodes, &nid);
                        let up = has_upstream(&root);
                        if up {
                            let _ = sync_pull(&root);
                        }
                        let _ = fs::write(&mdp, &body); // 받은 뒤에도 내 내용이 남게
                        git_in(&root, &["add", "-A", "--", ".sessions"]);
                        if git_in(&root, &["diff", "--cached", "--quiet", "--", ".sessions"]).ok {
                            format!("✓ {name} md 그대로예요 (바뀐 게 없음)")
                        } else {
                            let c = git_in(&root, &["commit", "-m", &format!("세션 md: {name} (일반 채팅)"), "--", ".sessions"]);
                            if !c.ok {
                                format!("⚠ 커밋 실패: {}", first_line(&c.err))
                            } else {
                                let ps = if up { git_in(&root, &["push", "--quiet"]) } else { git_in(&root, &["push", "-u", "origin", "HEAD"]) };
                                if ps.ok { format!("✓ {name} md 저장 · 깃허브 반영 {}", now()) } else { format!("⚠ 커밋은 했는데 푸시 실패: {}", first_line(&ps.err)) }
                            }
                        }
                    }
                }
            }
        };
        let _ = fs::write(res, out);
    }
}
/// 한글을 \uXXXX로 바꿔 ASCII만 남긴다 (PowerShell 출력 인코딩과 상관없이 안전)
fn ascii_json(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        if (c as u32) < 128 {
            o.push(c);
        } else {
            let mut b = [0u16; 2];
            for u in c.encode_utf16(&mut b) {
                o += &format!("\\u{:04x}", u);
            }
        }
    }
    o
}
/// skillbox-git-window --hook start <세션> <폴더> <source> / --hook prompt <세션>
pub fn hook(kind: &str, sid: &str, cwd: Option<&str>) {
    if sid.is_empty() {
        return;
    }
    if kind == "start" {
        if let Some(c) = cwd {
            record_session(sid, c);
        }
        edit_json(&injected_path(), |m| {
            m.remove(sid);
        });
    }
    if !ext_installed() {
        return;
    }
    let Some((text, key)) = context_for(sid) else { return };
    if read_json(&injected_path())[sid].as_str() == Some(key.as_str()) {
        return; // 바뀐 게 없으면 넣지 않는다 (토큰 절약)
    }
    edit_json(&injected_path(), |m| {
        m.insert(sid.to_string(), json!(key));
    });
    let ev = if kind == "start" { "SessionStart" } else { "UserPromptSubmit" };
    let out = json!({"hookSpecificOutput": {"hookEventName": ev, "additionalContext": text}});
    println!("{}", ascii_json(&serde_json::to_string(&out).unwrap_or_default()));
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Nodes {
        serde_json::from_str::<Value>(
            r#"{"h":{"name":"메인","parent":"p","ord":1,"head":true},"c":{"name":"전투","parent":"h","ord":2},
                "c1":{"name":"보스 AI","parent":"c","ord":3},"c2":{"name":"타격감","parent":"c","ord":4},
                "u":{"name":"UI","parent":"h","ord":5},"u1":{"name":"인벤토리","parent":"u","ord":6}}"#,
        )
        .unwrap()
        .as_object()
        .unwrap()
        .clone()
    }
    #[test]
    fn paths() {
        let n = sample();
        let r = Path::new("/x");
        assert_eq!(md_of(&n, "h", r), Path::new("/x/.sessions/메인.md"));
        assert_eq!(md_of(&n, "c1", r), Path::new("/x/.sessions/메인/전투/보스 AI.md"));
        assert_eq!(ancestors(&n, "c1"), vec!["h".to_string(), "c".to_string()]);
        assert_eq!(kids(&n, "c"), vec!["c1".to_string(), "c2".to_string()]);
    }
    #[test]
    fn uniq() {
        let mut n = sample();
        n["c2"]["name"] = json!("보스 AI");
        uniq_names(&mut n);
        assert_eq!(name_of(&n, "c2"), "보스 AI (2)");
    }
    #[test]
    fn plugin_version() {
        let v2 = json!({"version": 2, "plugins": {"skillbox-git@adrew-codex-duo": [{"scope": "user", "version": "0.16.0"}]}});
        assert_eq!(installed_version(&v2, "skillbox-git@adrew-codex-duo").as_deref(), Some("0.16.0"));
        let v1 = json!({"skillbox-git@adrew-codex-duo": {"version": "0.15.4"}});
        assert_eq!(installed_version(&v1, "skillbox-git@adrew-codex-duo").as_deref(), Some("0.15.4"));
        assert_eq!(installed_version(&v2, "nope@x"), None);
    }
    #[test]
    fn sum() {
        assert_eq!(summary("# a\n\n## 요약\n- 하나\n- 둘\n\n## 진행\n- x"), vec!["하나", "둘"]);
        assert_eq!(ascii_json("가a"), "\\uac00a");
    }
}

// ---------- 구글 드라이브 (rclone) ----------
// md가 아닌 파일(그림·영상·큰 파일)은 깃허브 대신 구글 드라이브에 둔다.
//   ~/.skillbox/bin/rclone.exe, ~/.skillbox/rclone.conf  (리모트 이름 "skillbox", 처음 한 번 브라우저 로그인)
//   저장소 .sessions/drive.json  {"folder": "<드라이브 폴더 ID>", "name": "skillbox-<프로젝트>"}  ← 팀원도 같은 폴더를 쓴다
//   프로젝트 폴더 drive/        드라이브의 로컬 복사본 (.gitignore)
//   ~/.skillbox/cache/drive-<프로젝트>.json  마지막으로 본 드라이브 파일 목록
fn rclone_exe() -> PathBuf {
    sb().join("bin").join(if cfg!(windows) { "rclone.exe" } else { "rclone" })
}
fn rclone_conf() -> PathBuf {
    sb().join("rclone.conf")
}
fn drive_logged_in() -> bool {
    fs::read_to_string(rclone_conf()).map(|s| s.contains("[skillbox]") && s.contains("token")).unwrap_or(false)
}
fn rclone(args: &[&str]) -> Out {
    let conf = rclone_conf().to_string_lossy().to_string();
    let mut a: Vec<&str> = vec!["--config", &conf];
    a.extend_from_slice(args);
    run(&home(), &rclone_exe().to_string_lossy(), &a)
}
fn drive_json(root: &Path) -> Value {
    read_json(&root.join(".sessions").join("drive.json"))
}
fn drive_remote(root: &Path) -> Option<String> {
    let id = drive_json(root)["folder"].as_str()?.to_string();
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return None;
    }
    Some(format!("skillbox,root_folder_id={id}:"))
}
fn drive_cache(full: &str) -> PathBuf {
    sb().join("cache").join(format!("drive-{}.json", fname(&full.replace('/', "-"))))
}
fn drive_local(root: &Path) -> PathBuf {
    root.join("drive")
}
fn drive_name_ok(n: &str) -> bool {
    !n.is_empty() && !n.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) && n != "." && n != ".."
}
/// 드라이브 칸에 보낼 것
fn drive_view(full: &str, root: &Path) -> Value {
    let ready = rclone_exe().exists() && drive_logged_in();
    let folder = drive_json(root)["folder"].as_str().unwrap_or("").to_string();
    let local = drive_local(root);
    let files: Vec<Value> = read_json(&drive_cache(full))["files"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|mut f| {
            let n = f["name"].as_str().unwrap_or("").to_string();
            f["local"] = json!(local.join(&n).exists());
            f
        })
        .collect();
    json!({"ready": ready, "folder": folder, "files": files, "at": read_json(&drive_cache(full))["at"].clone()})
}
/// .gitignore에 drive/ 한 줄
fn ensure_gitignore(root: &Path) -> bool {
    let p = root.join(".gitignore");
    let s = fs::read_to_string(&p).unwrap_or_default();
    if s.lines().any(|l| l.trim() == "drive/" || l.trim() == "/drive/") {
        return false;
    }
    let mut t = s.clone();
    if !t.is_empty() && !t.ends_with('\n') {
        t.push('\n');
    }
    t += "# 구글 드라이브 로컬 복사본 (skillbox)\ndrive/\n";
    fs::write(&p, t).is_ok()
}
fn commit_files(root: &Path, files: &[&str], msg: &str) -> String {
    let up = has_upstream(root);
    if up {
        let _ = sync_pull(root);
    }
    let mut a = vec!["add", "--"];
    a.extend_from_slice(files);
    git_in(root, &a);
    let mut d = vec!["diff", "--cached", "--quiet", "--"];
    d.extend_from_slice(files);
    if git_in(root, &d).ok {
        return String::new();
    }
    let mut c = vec!["commit", "-m", msg, "--"];
    c.extend_from_slice(files);
    if !git_in(root, &c).ok {
        return "⚠ 커밋 실패".into();
    }
    let ps = if up { git_in(root, &["push", "--quiet"]) } else { git_in(root, &["push", "-u", "origin", "HEAD"]) };
    if ps.ok { String::new() } else { format!("⚠ 푸시 실패: {}", first_line(&ps.err)) }
}

fn drive_login() -> Out {
    let _ = rclone(&["config", "delete", "skillbox"]); // 토큰 없이 남은 칸 지우고 새로
    rclone(&["config", "create", "skillbox", "drive", "scope=drive"])
}
/// 이 창이 띄운 rclone만 끈다 (로그인 포트를 잡고 있을 수 있음)
fn kill_rclone() {
    if cfg!(windows) {
        let p = rclone_exe().to_string_lossy().replace('\'', "''");
        let ps = format!("Get-Process rclone -EA 0 | Where-Object {{ $_.Path -eq '{p}' }} | Stop-Process -Force");
        let _ = run(&home(), "powershell", &["-NoProfile", "-Command", &ps]);
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
}

/// 드라이브 연결: rclone 받기 → 브라우저 로그인 → 이 프로젝트 폴더 만들기(또는 팀원이 만든 폴더 쓰기)
pub fn drive_setup() -> R {
    let Some((full, root, _)) = cur_entry() else { return (false, "프로젝트를 먼저 고르세요".into(), false) };
    // 1) rclone
    if !rclone_exe().exists() {
        if !cfg!(windows) {
            return (false, "rclone을 설치해 주세요".into(), false);
        }
        let tmp = sb().join("tmp").join("rclone");
        let _ = fs::remove_dir_all(&tmp);
        let _ = fs::create_dir_all(&tmp);
        let ts = tmp.to_string_lossy().to_string();
        let d = run(&tmp, "gh", &["release", "download", "-R", "rclone/rclone", "-p", "rclone-*-windows-amd64.zip", "-D", &ts]);
        if !d.ok {
            return (false, format!("rclone 받기 실패: {}", first_line(&d.err)), false);
        }
        let zip = fs::read_dir(&tmp).ok().and_then(|r| r.flatten().map(|e| e.path()).find(|p| p.extension().map(|x| x == "zip").unwrap_or(false)));
        let Some(zip) = zip else { return (false, "rclone 압축 파일을 못 찾았어요".into(), false) };
        let zs = zip.to_string_lossy().to_string();
        let x = run(&tmp, "tar", &["-xf", &zs, "-C", &ts]);
        if !x.ok {
            return (false, format!("rclone 풀기 실패: {}", first_line(&x.err)), false);
        }
        let mut found = None;
        if let Ok(rd) = fs::read_dir(&tmp) {
            for e in rd.flatten() {
                let p = e.path().join("rclone.exe");
                if p.exists() {
                    found = Some(p);
                }
            }
        }
        let Some(exe) = found else { return (false, "rclone.exe를 못 찾았어요".into(), false) };
        let _ = fs::create_dir_all(rclone_exe().parent().unwrap());
        if fs::copy(&exe, rclone_exe()).is_err() {
            return (false, "rclone 복사 실패".into(), false);
        }
        let _ = fs::remove_dir_all(&tmp);
    }
    // 2) 로그인 (브라우저가 열림, 끝날 때까지 기다림)
    if !drive_logged_in() {
        let mut c = drive_login();
        // 로그인용 포트(53682)를 못 열면: ① 남은 rclone 끄기 ② 윈도우가 막아 둔 포트 풀기(관리자 확인 한 번)
        if !drive_logged_in() && c.err.contains("53682") {
            kill_rclone();
            c = drive_login();
            if !drive_logged_in() && c.err.contains("53682") && cfg!(windows) {
                let _ = run(&home(), "powershell", &["-NoProfile", "-Command",
                    "Start-Process powershell -Verb RunAs -Wait -WindowStyle Hidden -ArgumentList '-NoProfile','-Command','net stop winnat; net start winnat'"]);
                c = drive_login();
            }
        }
        if !drive_logged_in() {
            let why = if c.err.contains("53682") { "로그인 포트를 윈도우가 막고 있어요 (관리자 창에서 ‘예’를 눌러 주세요)".to_string() } else { first_line(&c.err) };
            return (false, format!("구글 로그인을 못 했어요: {why} → 다시 ‘드라이브 연결’"), true);
        }
    }
    // 3) 폴더: 저장소에 적힌 폴더가 있으면 그걸 쓰고(팀원), 없으면 내 드라이브에 만든다
    let (_, pname) = split_full(&full);
    if let Some(remote) = drive_remote(&root) {
        let t = rclone(&["lsjson", &remote, "--max-depth", "1"]);
        if !t.ok {
            return (false, "드라이브 폴더에 들어갈 수 없어요 → 팀장에게 드라이브 폴더 공유를 부탁하세요 (내 구글 계정으로)".into(), true);
        }
        let _ = drive_refresh_inner(&full, &root);
        return (true, "드라이브 연결 완료 · 팀 폴더를 써요".into(), true);
    }
    let name = format!("skillbox-{pname}");
    let m = rclone(&["mkdir", &format!("skillbox:{name}")]);
    if !m.ok {
        return (false, format!("드라이브 폴더 만들기 실패: {}", first_line(&m.err)), true);
    }
    let l = rclone(&["lsjson", "skillbox:", "--dirs-only", "--max-depth", "1"]);
    let id = serde_json::from_str::<Value>(&l.out)
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .find(|d| d["Name"].as_str() == Some(name.as_str()))
        .and_then(|d| d["ID"].as_str().map(String::from))
        .unwrap_or_default();
    if id.is_empty() {
        return (false, "드라이브 폴더 ID를 못 찾았어요".into(), true);
    }
    ensure_sessions(&root, &pname);
    write_json(&root.join(".sessions").join("drive.json"), &json!({"folder": id, "name": name}));
    let gi = ensure_gitignore(&root);
    let mut files = vec![".sessions/drive.json"];
    if gi {
        files.push(".gitignore");
    }
    let warn = commit_files(&root, &files, "드라이브 연결: 구글 드라이브 폴더 (skillbox)");
    let _ = fs::create_dir_all(drive_local(&root));
    let _ = drive_refresh_inner(&full, &root);
    (warn.is_empty(), format!("드라이브 연결 완료 · 내 드라이브 ‘{name}’ 폴더{}", if warn.is_empty() { String::new() } else { format!(" · {warn}") }), true)
}
fn drive_refresh_inner(full: &str, root: &Path) -> Result<usize, String> {
    let remote = drive_remote(root).ok_or("드라이브 연결 전이에요")?;
    let o = rclone(&["lsjson", &remote, "--files-only", "--max-depth", "1", "--no-mimetype"]);
    if !o.ok {
        return Err(first_line(&o.err));
    }
    let files: Vec<Value> = serde_json::from_str::<Value>(&o.out)
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .map(|f| json!({"name": f["Name"], "size": f["Size"], "id": f["ID"], "time": f["ModTime"]}))
        .collect();
    let n = files.len();
    write_json(&drive_cache(full), &json!({"files": files, "at": now()}));
    Ok(n)
}
fn drive_ctx() -> Result<(String, PathBuf, String), R> {
    let Some((full, root, _)) = cur_entry() else { return Err((false, "프로젝트를 먼저 고르세요".into(), false)) };
    if !rclone_exe().exists() || !drive_logged_in() {
        return Err((false, "드라이브 연결 전이에요 → ‘드라이브 연결’".into(), false));
    }
    let Some(remote) = drive_remote(&root) else { return Err((false, "이 프로젝트는 드라이브 연결 전이에요 → ‘드라이브 연결’".into(), false)) };
    Ok((full, root, remote))
}
pub fn drive_refresh() -> R {
    let (full, root, _) = match drive_ctx() { Ok(x) => x, Err(e) => return e };
    match drive_refresh_inner(&full, &root) {
        Ok(n) => (true, format!("드라이브 파일 {n}개 · {}", now()), true),
        Err(e) => (false, format!("드라이브 목록 실패: {e}"), true),
    }
}
/// 파일 골라 올리기: 파일 창 → drive/에 복사 → 드라이브에 올림
pub fn drive_upload() -> R {
    let (full, root, remote) = match drive_ctx() { Ok(x) => x, Err(e) => return e };
    let picked = sb().join("tmp").join("picked.txt");
    let _ = fs::create_dir_all(picked.parent().unwrap());
    let _ = fs::remove_file(&picked);
    let ps = format!(
        "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.OpenFileDialog; $d.Multiselect = $true; $d.Title = '드라이브에 올릴 파일'; \
         if ($d.ShowDialog() -eq 'OK') {{ [IO.File]::WriteAllLines('{}', $d.FileNames, (New-Object Text.UTF8Encoding $false)) }}",
        picked.to_string_lossy().replace('\'', "''")
    );
    let _ = run(&home(), "powershell", &["-NoProfile", "-STA", "-Command", &ps]);
    let list: Vec<PathBuf> = fs::read_to_string(&picked).unwrap_or_default().lines().filter(|l| !l.trim().is_empty()).map(PathBuf::from).collect();
    if list.is_empty() {
        return (true, "올릴 파일을 고르지 않았어요".into(), false);
    }
    let local = drive_local(&root);
    let _ = fs::create_dir_all(&local);
    let mut ok = Vec::new();
    let mut bad = Vec::new();
    for p in list {
        let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        if !drive_name_ok(&name) {
            continue;
        }
        let dest = local.join(&name);
        if p != dest {
            let _ = fs::copy(&p, &dest);
        }
        let ds = dest.to_string_lossy().to_string();
        if rclone(&["copyto", &ds, &format!("{remote}{name}")]).ok { ok.push(name) } else { bad.push(name) }
    }
    let _ = drive_refresh_inner(&full, &root);
    let mut m = format!("드라이브에 {}개 올렸어요", ok.len());
    if !bad.is_empty() {
        m += &format!(" · ⚠ 실패: {}", bad.join(", "));
    }
    (bad.is_empty(), m, true)
}
/// 하나 받기 (name) 또는 전부 받기 ("*")
pub fn drive_get(name: &str) -> R {
    let (_, root, remote) = match drive_ctx() { Ok(x) => x, Err(e) => return e };
    let local = drive_local(&root);
    let _ = fs::create_dir_all(&local);
    let ls = local.to_string_lossy().to_string();
    if name == "*" {
        let o = rclone(&["copy", &remote, &ls, "--max-depth", "1"]);
        return if o.ok { (true, format!("드라이브 파일을 모두 받았어요 · {}", local.display()), true) } else { (false, format!("받기 실패: {}", first_line(&o.err)), true) };
    }
    if !drive_name_ok(name) {
        return (false, "파일 이름이 이상해요".into(), false);
    }
    let d = local.join(name).to_string_lossy().to_string();
    let o = rclone(&["copyto", &format!("{remote}{name}"), &d]);
    if o.ok { (true, format!("받았어요 · drive\\{name}"), true) } else { (false, format!("받기 실패: {}", first_line(&o.err)), true) }
}
/// 로컬 파일 열기 (없으면 먼저 받음)
pub fn drive_open(name: &str) -> R {
    let Some((_, root, _)) = cur_entry() else { return (false, "프로젝트를 먼저 고르세요".into(), false) };
    if !drive_name_ok(name) {
        return (false, "파일 이름이 이상해요".into(), false);
    }
    let p = drive_local(&root).join(name);
    if !p.exists() {
        let r = drive_get(name);
        if !r.0 {
            return r;
        }
    }
    let ps = p.to_string_lossy().to_string();
    let _ = if cfg!(windows) { run(&root, "explorer.exe", &[&ps]) } else { run(&root, "xdg-open", &[&ps]) };
    (true, format!("열었어요 · drive\\{name}"), false)
}
/// 브라우저로 드라이브 파일·폴더 열기 (공유는 거기서)
pub fn drive_web(id: &str) -> R {
    let Some((_, root, _)) = cur_entry() else { return (false, "프로젝트를 먼저 고르세요".into(), false) };
    let url = if id == "folder" {
        let f = drive_json(&root)["folder"].as_str().unwrap_or("").to_string();
        if f.is_empty() {
            return (false, "드라이브 연결 전이에요".into(), false);
        }
        format!("https://drive.google.com/drive/folders/{f}")
    } else if id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        format!("https://drive.google.com/file/d/{id}/view")
    } else {
        return (false, "ID가 이상해요".into(), false);
    };
    let _ = if cfg!(windows) { run(&root, "explorer.exe", &[&url]) } else { run(&root, "xdg-open", &[&url]) };
    (true, if id == "folder" { "브라우저에서 드라이브 폴더를 열었어요 · 팀원 공유는 거기서 ‘공유’".into() } else { "브라우저에서 열었어요".into() }, false)
}
pub fn drive_rm(name: &str) -> R {
    let (full, root, remote) = match drive_ctx() { Ok(x) => x, Err(e) => return e };
    if !drive_name_ok(name) {
        return (false, "파일 이름이 이상해요".into(), false);
    }
    let o = rclone(&["deletefile", &format!("{remote}{name}")]);
    let _ = drive_refresh_inner(&full, &root);
    if o.ok { (true, format!("드라이브에서 지웠어요 · {name} (드라이브 휴지통에서 되살릴 수 있어요, 로컬 drive\\ 복사본은 그대로)"), true) } else { (false, format!("지우기 실패: {}", first_line(&o.err)), true) }
}
