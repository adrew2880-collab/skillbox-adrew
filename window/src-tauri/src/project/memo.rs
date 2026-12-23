//! 팀 메모판. 메모 하나 = 저장소의 .sessions/notes/<id>.json 하나라서 둘이 같이 붙여도 겹치지 않는다.
//! 깃허브의 최신 상태 위에 메모만 담은 커밋을 만들어 바로 올린다.
//! 작업 폴더와 이 PC에만 저장한 기록은 건드리지도, 같이 올리지도 않는다.
use super::*;

const DIR: &str = ".sessions/notes";
/// 이 제목의 기록은 보드와 "받을 변경" 수에서 뺀다
pub const SUBJECT: &str = "가계도: 메모";
const MAX: usize = 1000;

fn id_ok(id: &str) -> bool {
    id.len() <= 40 && id.split_once('-').map(|(a, b)| !a.is_empty() && !b.is_empty() && a.chars().all(|c| c.is_ascii_digit()) && b.chars().all(|c| c.is_ascii_hexdigit())).unwrap_or(false)
}
/// git grep 결과 줄 → (id, 내용)
fn parse(out: &str) -> Vec<(String, Value)> {
    out.lines().filter_map(|l| {
        let (_, r) = l.split_once(&format!("{DIR}/"))?;
        let (id, j) = r.split_once(".json:")?;
        let v: Value = serde_json::from_str(j).ok()?;
        if id_ok(id) && v["t"].is_string() { Some((id.to_string(), v)) } else { None }
    }).collect()
}
/// 깃허브에 올라와 있는 메모 (최근 것부터). 받기를 누르지 않아도 보인다
pub fn list(root: &Path) -> Vec<Value> {
    let me = account();
    let mut v: Vec<Value> = parse(&git_in(root, &["grep", "-I", "--no-color", "-e", "", "@{u}", "--", DIR]).out).into_iter().map(|(id, n)| {
        let by = n["by"].as_str().unwrap_or("");
        let at = n["at"].as_i64().unwrap_or(0);
        json!({"id": id, "t": n["t"], "by": by, "ts": at, "d": share::when(at), "c": n["c"].as_i64().unwrap_or(0).clamp(0, 3), "mine": by.eq_ignore_ascii_case(&me), "ed": n["ed"].is_i64()})
    }).collect();
    v.sort_by_key(|n| -n["ts"].as_i64().unwrap_or(0));
    v.truncate(100);
    v
}
fn tree(root: &Path, args: &[&str], index: &Path) -> Out {
    match cmd(root, "git", args).env("GIT_INDEX_FILE", index).output() {
        Ok(o) => Out { ok: o.status.success(), out: String::from_utf8_lossy(&o.stdout).trim().into(), err: String::from_utf8_lossy(&o.stderr).trim().into() },
        Err(e) => Out { ok: false, out: String::new(), err: e.to_string() },
    }
}
/// 최신 원격 위에 파일 하나만 바꾼 커밋을 만들어 올린다. body가 없으면 지운다
fn publish(root: &Path, rel: &str, body: Option<&str>) -> Result<(), String> {
    let up = git_in(root, &["rev-parse", "--abbrev-ref", "@{u}"]).out;
    let (remote, branch) = up.split_once('/').ok_or("먼저 이 프로젝트를 저장소에 한 번 올려 주세요")?;
    let tmp = sb().join("cache").join(format!("memo-{}-{}", std::process::id(), chrono::Local::now().timestamp_millis()));
    let _ = fs::create_dir_all(sb().join("cache"));
    let (index, text) = (tmp.with_extension("idx"), tmp.with_extension("json"));
    let ok = |o: Out| if o.ok { Ok(o.out) } else { Err(first_line(&o.err)) };
    let once = || -> Result<(), String> {
        ok(git_in(root, &["fetch", "--quiet"]))?;
        let base = ok(git_in(root, &["rev-parse", "@{u}"]))?;
        ok(tree(root, &["read-tree", &base], &index))?;
        if let Some(b) = body {
            fs::write(&text, b).map_err(|e| e.to_string())?;
            let blob = ok(git_in(root, &["hash-object", "-w", "--no-filters", "--", &text.to_string_lossy()]))?;
            ok(tree(root, &["update-index", "--add", "--cacheinfo", &format!("100644,{blob},{rel}")], &index))?;
        } else {
            ok(tree(root, &["update-index", "--force-remove", "--", rel], &index))?;
        }
        let t = ok(tree(root, &["write-tree"], &index))?;
        if ok(git_in(root, &["rev-parse", &format!("{base}^{{tree}}")]))? == t {
            return Ok(()); // 이미 그 상태
        }
        let c = ok(git_in(root, &["commit-tree", &t, "-p", &base, "-m", SUBJECT]))?;
        ok(git_in(root, &["push", "--quiet", remote, &format!("{c}:refs/heads/{branch}")])).map(|_| ())
    };
    // 그 사이 친구가 올렸으면 새로 받아 다시 만든다
    let r = once().or_else(|_| once());
    let _ = fs::remove_file(&index);
    let _ = fs::remove_file(&text);
    r
}
/// what: add | edit | del. 내용은 {"t": 글, "c": 색 0~3}
pub fn do_memo(what: &str, id: &str, payload: &str) -> R {
    let Some((_, root, _)) = cur_entry() else { return (false, "프로젝트를 먼저 고르세요".into(), false) };
    let now_ts = chrono::Local::now();
    let id = if what == "add" { format!("{}-{}", now_ts.timestamp_millis(), &hash_str(&account())[..6]) } else { id.to_string() };
    if !id_ok(&id) {
        return (false, "메모를 찾지 못했어요".into(), true);
    }
    let rel = format!("{DIR}/{id}.json");
    let old = if what == "add" { None } else { list(&root).into_iter().find(|n| n["id"] == id.as_str()) };
    if what != "add" && old.is_none() {
        return (false, "이미 떼어 낸 메모예요".into(), true);
    }
    let body = if what == "del" { None } else {
        let v: Value = serde_json::from_str(payload).unwrap_or_default();
        let t = share::mask(v["t"].as_str().unwrap_or("").trim());
        if t.is_empty() {
            return (false, "메모 내용을 적어 주세요".into(), false);
        }
        if t.chars().count() > MAX {
            return (false, format!("메모는 {MAX}자까지 쓸 수 있어요 → 긴 글은 md로 만들어 주세요"), false);
        }
        let mut n = json!({"t": t, "c": v["c"].as_i64().unwrap_or(0).clamp(0, 3), "by": account(), "at": now_ts.timestamp()});
        if let Some(o) = &old {
            if o["mine"] != true {
                return (false, "내가 쓴 메모만 고칠 수 있어요".into(), true);
            }
            n["at"] = o["ts"].clone();
            n["ed"] = json!(now_ts.timestamp());
        }
        Some(n.to_string()) // 한 줄 JSON (git grep으로 한 번에 읽는다)
    };
    match publish(&root, &rel, body.as_deref()) {
        Ok(_) => (true, match what { "add" => "메모를 붙였어요 → 팀원 창에도 1분 안에 보여요", "edit" => "메모를 고쳤어요", _ => "메모를 떼었어요" }.into(), true),
        Err(e) => (false, format!("메모를 올리지 못했어요: {e}"), false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notes() {
        assert!(id_ok("1766450000000-a1b2c3") && !id_ok("../x-1") && !id_ok("1-") && !id_ok("12"));
        let o = "@{u}:.sessions/notes/12-ab.json:{\"t\":\"안녕: .json:\\n둘\"}\n@{u}:.sessions/notes/13-ab.json:깨짐\n@{u}:.sessions/notes/x.json:{\"t\":\"a\"}";
        let v = parse(o);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].1["t"], "안녕: .json:\n둘");
    }
}
