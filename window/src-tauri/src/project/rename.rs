//! 이름 바꾸기. 바뀐 이력을 저장소에 남겨서, 예전 기록도 모두의 창에서 새 이름으로 보인다.
//! .sessions/renames.json: [{"from": 예전 경로, "to": 새 경로, "t": 바꾼 때(초)}]
use super::*;

pub struct Move {
    from: String,
    to: String,
    t: i64,
}
fn file(root: &Path) -> PathBuf {
    root.join(".sessions").join("renames.json")
}
pub fn load(root: &Path) -> Vec<Move> {
    let mut v: Vec<Move> = read_json(&file(root))["list"].as_array().into_iter().flatten()
        .filter_map(|m| Some(Move { from: m["from"].as_str()?.into(), to: m["to"].as_str()?.into(), t: m["t"].as_i64()? }))
        .filter(|m| safe_rel(&m.from) && safe_rel(&m.to))
        .collect();
    v.sort_by_key(|m| m.t);
    v
}
pub fn add(root: &Path, moves: &[(String, String)]) {
    if moves.is_empty() {
        return;
    }
    let t = chrono::Local::now().timestamp();
    let mut l = read_json(&file(root))["list"].as_array().cloned().unwrap_or_default();
    l.extend(moves.iter().map(|(a, b)| json!({"from": a, "to": b, "t": t})));
    write_json(&file(root), &json!({"list": l}));
}
fn follow(moves: &[Move], path: &str, since: i64) -> String {
    let mut p = path.to_string();
    for m in moves.iter().filter(|m| m.t >= since) {
        if m.from == p {
            p = m.to.clone();
        }
    }
    p
}
/// ts 때 path였던 파일의 지금 경로. 이름을 바꾼 줄 모르고 늦게 올린 기록이면 처음부터 다시 따라간다
pub fn now_path(root: &Path, moves: &[Move], path: &str, ts: i64) -> String {
    let p = follow(moves, path, ts);
    if p == path && !root.join(&p).exists() { follow(moves, path, 0) } else { p }
}
fn stem(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p).trim_end_matches(".md")
}
/// ts 때 이 이름이던 세션의 지금 이름
pub fn now_session(root: &Path, nodes: &Nodes, moves: &[Move], name: &str, ts: i64) -> String {
    let f = fname(name);
    let hit = |m: &&Move| m.from.starts_with(".sessions/") && !m.from.starts_with(".sessions/_md/") && stem(&m.from) == f;
    let live = || nodes.iter().any(|(_, n)| !is_card(n) && n["name"].as_str() == Some(name));
    let from = moves.iter().filter(|m| m.t >= ts).find(hit).map(|m| (m, ts))
        .or_else(|| if live() { None } else { moves.iter().rev().find(hit).map(|m| (m, m.t)) });
    let Some((m, since)) = from else { return name.into() };
    session_at(root, nodes, &follow(moves, &m.from, since)).unwrap_or_else(|| name.into())
}
/// 이 경로가 세션 md면 세션 이름
pub fn session_at(root: &Path, nodes: &Nodes, path: &str) -> Option<String> {
    nodes.iter().find(|(k, n)| !is_card(n) && rel(root, &md_of(nodes, k, root)) == path).map(|(k, _)| name_of(nodes, k))
}
pub fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

/// md 파일 이름 바꾸기 (세션 md는 do_save가 한다). 팀 모두에게 바로 올라간다
pub fn do_md_name(path: &str, name: &str) -> R {
    let Some((_, root, _)) = cur_entry() else { return (false, "프로젝트를 먼저 고르세요".into(), true) };
    let name = name.trim();
    let base = fname(if name.to_lowercase().ends_with(".md") { &name[..name.len() - 3] } else { name });
    let inner = path.starts_with(".sessions/") && !path.starts_with(".sessions/_md/");
    if name.is_empty() || !safe_rel(path) || inner || !path.to_lowercase().ends_with(".md") {
        return (false, "이 파일의 이름은 바꿀 수 없어요".into(), true);
    }
    let to = match path.rsplit_once('/') { Some((d, _)) => format!("{d}/{base}.md"), None => format!("{base}.md") };
    if to == path {
        return (true, "이름이 그대로예요".into(), true);
    }
    let up = has_upstream(&root);
    if up {
        let p = sync_pull(&root);
        if !p.ok {
            return (false, format!("깃허브와 합치다 겹치는 곳이 생겼어요: {} → 이 폴더에서 충돌을 정리한 뒤 다시", first_line(&p.err)), true);
        }
    }
    if !root.join(path).exists() {
        return (false, "그 파일이 없어요. 친구가 먼저 바꿨을 수 있어요 → 새로 불러온 목록에서 다시 고르세요".into(), true);
    }
    // 대소문자만 바꾸는 것은 같은 파일이라 괜찮다
    if root.join(&to).exists() && to.to_lowercase() != path.to_lowercase() {
        return (false, format!("{base}.md가 이미 있어요 → 다른 이름을 쓰세요"), true);
    }
    let done = format!("{} → {base}.md로 바꿨어요", path.rsplit('/').next().unwrap_or(path));
    let moved = [(path.to_string(), to.clone())];
    if !git_in(&root, &["ls-files", "--error-unmatch", "--", path]).ok {
        // 아직 올린 적 없는 파일: 다음에 올릴 때 새 이름으로 올라간다
        return match fs::rename(root.join(path), root.join(&to)) {
            Ok(_) => {
                add(&root, &moved);
                (true, done, true)
            }
            Err(e) => (false, format!("이름을 바꾸지 못했어요: {e}"), true),
        };
    }
    // 이름만 커밋한다. 아직 저장하지 않은 내용은 그대로 저장 전으로 남는다
    git_in(&root, &["reset", "-q"]);
    let m = git_in(&root, &["mv", "--", path, &to]);
    if !m.ok {
        return (false, format!("이름을 바꾸지 못했어요: {} → 파일이 열려 있으면 닫고 다시", first_line(&m.err)), true);
    }
    add(&root, &moved);
    git_in(&root, &["add", "--", ".sessions/renames.json"]);
    let msg = format!("가계도: 이름 {} → {base}.md", path.rsplit('/').next().unwrap_or(path));
    let c = git_in(&root, &["commit", "-q", "-m", &msg]);
    if !c.ok {
        return (false, format!("커밋 실패: {} → 깃 이름·이메일을 확인", first_line(&c.err)), true);
    }
    let mut ps = if up { git_in(&root, &["push", "--quiet"]) } else { git_in(&root, &["push", "-u", "origin", "HEAD"]) };
    if !ps.ok && up && sync_pull(&root).ok {
        ps = git_in(&root, &["push", "--quiet"]);
    }
    if ps.ok { (true, format!("{done} · 친구 창에도 보여요"), true) } else { (false, format!("이 PC에서는 바꿨는데 올리지 못했어요: {} → 저장소에 올리기를 누르세요", first_line(&ps.err)), true) }
}

/// 세션 이름 바꾸기 (id: Claude Code 세션 id 또는 목록 id)
pub fn do_session_name(id: &str, name: &str) -> R {
    let Some((full, root, _)) = cur_entry() else { return (false, "프로젝트를 먼저 고르세요".into(), true) };
    let name = name.trim();
    if name.is_empty() || name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) {
        return (false, "이름에 \\ / : * ? \" < > | 는 못 써요".into(), true);
    }
    let (mut nodes, base) = read_tree(&root);
    let Some(k) = nodes.iter().find(|(k, n)| !is_card(n) && (k.as_str() == id || n["sid"].as_str() == Some(id))).map(|(k, _)| k.clone()) else {
        return (false, "아직 저장한 적 없는 세션이에요 → 저장할 때 이름을 정해요".into(), true);
    };
    let old = name_of(&nodes, &k);
    nodes[k.as_str()]["name"] = json!(name);
    do_save(&base, &format!("가계도: 이름 {old} → {name}"), &json!({"nodes": nodes, "pending": local_pending(&full)}).to_string())
}
/// md 합치기 마무리. 합친 글은 Claude Code가 into에 먼저 써 둔다.
/// 원본은 이 PC에 보관하고 지운다. 원본을 읽던 세션과 즐겨찾기는 합친 md를 따라간다. 올리지는 않는다
pub fn do_merge(into: &str, from: &str) -> R {
    let Some((_, root, _)) = cur_entry() else { return (false, "프로젝트를 먼저 고르세요".into(), true) };
    let ok = |f: &str| safe_rel(f) && f.to_lowercase().ends_with(".md") && head::allowed(f);
    let mut src: Vec<&str> = Vec::new();
    for f in from.lines().map(str::trim).filter(|f| !f.is_empty() && f.to_lowercase() != into.to_lowercase()) {
        if !src.contains(&f) {
            src.push(f);
        }
    }
    if src.is_empty() {
        return (false, "합칠 원본 md를 한 줄에 하나씩 적어 주세요".into(), true);
    }
    if let Some(f) = std::iter::once(into).chain(src.iter().copied()).find(|f| !ok(f)).or_else(|| src.iter().copied().find(|f| *f == ".sessions/PROJECT.md")) {
        return (false, format!("{f}는 합칠 수 없어요 (세션 md, 프로젝트 공통, 규칙 파일은 지우지 않아요)"), true);
    }
    let text = |f: &str| fs::read_to_string(root.join(f)).unwrap_or_default();
    let new: HashSet<String> = share::plain(&text(into)).into_iter().collect();
    if new.is_empty() {
        return (false, format!("{into}에 합친 글이 없어요 → 먼저 합친 글을 써 주세요"), true);
    }
    if let Some(f) = src.iter().find(|f| !root.join(f).is_file()) {
        return (false, format!("{f} 파일이 없어요 → 목록을 다시 확인"), true);
    }
    let lost = src.iter().flat_map(|f| share::plain(&text(f))).filter(|l| !new.contains(l)).count();
    // 하나라도 보관하지 못하면 아무것도 지우지 않는다
    let keep = sb().join("merged").join(chrono::Local::now().format("%Y%m%d-%H%M%S%3f").to_string());
    for f in &src {
        let to = keep.join(f);
        if let Err(e) = fs::create_dir_all(to.parent().unwrap_or(&keep)).and_then(|_| fs::copy(root.join(f), &to).map(|_| ())) {
            return (false, format!("원본을 보관하지 못해서 그만뒀어요: {e}"), true);
        }
    }
    let mut moves: Vec<(String, String)> = Vec::new();
    let mut err = String::new();
    for f in &src {
        match fs::remove_file(root.join(f)) {
            Ok(_) => moves.push((f.to_string(), into.to_string())),
            Err(e) => err = format!("{f}를 지우지 못했어요: {e} → 파일을 닫고 다시"),
        }
    }
    add(&root, &moves);
    if !err.is_empty() {
        return (false, err, true);
    }
    let note = if lost > 0 { format!(" · 원본에 있던 {lost}줄은 합친 글에 똑같이는 없어요(고쳐 썼거나 빠짐)") } else { String::new() };
    (true, format!("{}개를 {into}로 합쳤어요{note} · 원본 보관: {} · 아직 이 PC에만 있어요", src.len(), keep.display()), true)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mv(from: &str, to: &str, t: i64) -> Move {
        Move { from: from.into(), to: to.into(), t }
    }
    #[test]
    fn names_follow() {
        let r = Path::new("/none");
        let n = |v: Value| v.as_object().unwrap().clone();
        let nodes = n(json!({"a": {"name": "보스전", "parent": "p"}, "b": {"name": "전투", "parent": "p"}}));
        // 전투 → 싸움(100초) → 보스전(200초), 그 뒤 새 세션이 '전투' 이름을 다시 씀
        let m = vec![mv(".sessions/전투.md", ".sessions/싸움.md", 100), mv(".sessions/싸움.md", ".sessions/보스전.md", 200)];
        assert_eq!(now_session(r, &nodes, &m, "전투", 50), "보스전");
        assert_eq!(now_session(r, &nodes, &m, "싸움", 150), "보스전");
        assert_eq!(now_session(r, &nodes, &m, "전투", 300), "전투");
        assert_eq!(now_session(r, &nodes, &m, "싸움", 300), "보스전"); // 늦게 올린 기록
        assert_eq!(now_session(r, &nodes, &m, "UI", 50), "UI");
        let f = vec![mv("a.md", "b.md", 10), mv("b.md", "a.md", 20)];
        assert_eq!(now_path(r, &f, "a.md", 5), "a.md");
        assert_eq!(now_path(r, &f, "b.md", 15), "a.md");
    }
}
