// skillbox git 창: 확정 디자인 HTML을 띄우고, 채팅으로 보내던 명령을 직접 실행한다.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use regex::Regex;
use serde_json::{json, Map, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::UNIX_EPOCH,
};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager, WindowEvent,
};

mod project;

const SKILL_REPO: &str = "adrew2880-collab/skillbox-adrew";

// ---------- 경로·파일 ----------
fn home() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}
fn sb() -> PathBuf {
    home().join(".skillbox")
}
fn read_json(p: &Path) -> Value {
    fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str(s.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_else(|| json!({}))
}
fn write_json(p: &Path, v: &Value) {
    if let Some(d) = p.parent() {
        let _ = fs::create_dir_all(d);
    }
    let _ = fs::write(p, serde_json::to_string_pretty(v).unwrap_or_default());
}
fn data_path() -> PathBuf {
    sb().join("cache").join("data.json")
}
fn team_path() -> PathBuf {
    sb().join("cache").join("team.json")
}
fn edit_json(p: &Path, f: impl FnOnce(&mut Map<String, Value>)) {
    let mut v = read_json(p);
    if !v.is_object() {
        v = json!({});
    }
    f(v.as_object_mut().unwrap());
    write_json(p, &v);
}
/// 지금 Claude Code가 일하는 폴더 (SessionStart 훅이 ~/.skillbox/current.json에 적는다)
fn is_repo(p: &Path) -> bool {
    p.ancestors().any(|a| a.join(".git").exists())
}
/// 깃 작업 폴더: 세션 폴더가 깃 저장소면 그것, 아니면(임시 폴더 등) 프로젝트 칸에서 고른 프로젝트 폴더
fn project() -> PathBuf {
    // 프로젝트 칸에서 고른 프로젝트가 기준. 없으면 세션 폴더(깃 저장소일 때), 그다음 세션 폴더 그대로
    let pj = read_json(&sb().join("projects.json"));
    let picked = pj["cur"].as_str().and_then(|k| pj["list"][k]["path"].as_str()).map(PathBuf::from).filter(|p| is_repo(p));
    let cwd = read_json(&sb().join("current.json"))["cwd"].as_str().map(PathBuf::from).filter(|p| p.exists());
    picked.or_else(|| cwd.clone().filter(|c| is_repo(c))).or(cwd).unwrap_or_else(home)
}
fn now() -> String {
    chrono::Local::now().format("%H:%M").to_string()
}

// ---------- 명령 실행 ----------
struct Out {
    ok: bool,
    out: String,
    err: String,
}
fn cmd(dir: &Path, prog: &str, args: &[&str]) -> Command {
    let mut c = Command::new(prog);
    c.args(args).current_dir(dir);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // 검은 콘솔 창 안 띄움
    }
    c
}
fn run(dir: &Path, prog: &str, args: &[&str]) -> Out {
    match cmd(dir, prog, args).output() {
        Ok(o) => Out {
            ok: o.status.success(),
            out: String::from_utf8_lossy(&o.stdout).trim().to_string(),
            err: String::from_utf8_lossy(&o.stderr).trim().to_string(),
        },
        Err(e) => Out { ok: false, out: String::new(), err: e.to_string() },
    }
}
fn git(args: &[&str]) -> Out {
    run(&project(), "git", args)
}
fn gh(args: &[&str]) -> Out {
    run(&project(), "gh", args)
}
fn first_line(s: &str) -> String {
    s.lines().last().unwrap_or("").chars().take(120).collect()
}

fn account() -> String {
    if let Some(a) = read_json(&sb().join("config.json"))["account"].as_str() {
        if !a.is_empty() {
            return a.to_string();
        }
    }
    let o = gh(&["api", "user", "-q", ".login"]);
    if o.ok && !o.out.is_empty() {
        edit_json(&sb().join("config.json"), |m| {
            m.insert("account".into(), json!(o.out));
        });
        o.out
    } else {
        String::new()
    }
}
/// origin 원격의 (계정, 저장소)
fn origin() -> Option<(String, String)> {
    let o = git(&["remote", "get-url", "origin"]);
    if !o.ok {
        return None;
    }
    let re = Regex::new(r"github\.com[/:]([^/]+)/([^/\s]+?)(?:\.git)?/?$").unwrap();
    re.captures(&o.out).map(|c| (c[1].to_string(), c[2].to_string()))
}

// ---------- 화면 데이터 ----------
fn installed() -> Map<String, Value> {
    let mut m = Map::new();
    if let Ok(rd) = fs::read_dir(home().join(".claude").join("skills")) {
        for e in rd.flatten() {
            if e.path().join("SKILL.md").exists() {
                m.insert(e.file_name().to_string_lossy().to_string(), json!(1));
            }
        }
    }
    m
}
fn presets() -> Value {
    let p = sb().join("presets.json");
    if p.exists() {
        return read_json(&p);
    }
    json!({"게임 개발 (코덱스)": ["codex-duo","codex-duo-code","codex-duo-art","git","github-hub","dtn-walkframe-making"]})
}
fn short_date(iso: &str) -> String {
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    if iso.starts_with(&today) {
        "오늘".into()
    } else {
        iso.get(5..10).unwrap_or("").to_string()
    }
}
fn refresh_repos() {
    // 내 저장소 + 초대받아 들어간 저장소(협업자)까지
    let o = gh(&["api", "user/repos?affiliation=owner,collaborator,organization_member&sort=pushed&per_page=60"]);
    if !o.ok {
        return;
    }
    if let Ok(Value::Array(list)) = serde_json::from_str::<Value>(&o.out) {
        let repos: Vec<Value> = list
            .iter()
            .map(|r| {
                json!({
                    "n": r["name"],
                    "o": r["owner"]["login"],
                    "v": r["visibility"].as_str().unwrap_or("private").to_lowercase(),
                    "d": short_date(r["pushed_at"].as_str().unwrap_or(""))
                })
            })
            .collect();
        edit_json(&data_path(), |m| {
            m.insert("repos".into(), json!(repos));
        });
    }
}

#[tauri::command]
fn load_data(view: String) -> Value {
    if view.starts_with("project") {
        return project::load_project(view == "project-big");
    }
    if view == "main" {
        // adrew-project 스킬 자동 업데이트 (창이 켜질 때 한 번, 뒤에서)
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| {
            std::thread::spawn(|| {
                project::auto_update_ext();
                project::auto_update_plugins();
            });
            // 일반 채팅(/project 명령)과 주고받기: 10초마다
            std::thread::spawn(|| loop {
                project::chat_sync();
                std::thread::sleep(std::time::Duration::from_secs(10));
            });
        });
    }
    let d = read_json(&data_path());
    let acct = account();
    let proj = project();
    let (o_owner, o_name) = origin().unwrap_or_default();
    let o_repo = if o_name.is_empty() || o_owner.eq_ignore_ascii_case(&acct) { o_name } else { format!("{o_owner}/{o_name}") };
    let repos: Vec<Value> = d["repos"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|r| if r.is_string() { json!({"n": r, "v": "private", "d": ""}) } else { r })
        .map(|mut r| {
            // 초대받은 남의 저장소는 "주인/이름"으로 보여 준다 (화면이 주인을 알고 그대로 쓴다)
            if let Some(o) = r["o"].as_str().filter(|o| !o.eq_ignore_ascii_case(&acct)) {
                r["n"] = json!(format!("{o}/{}", r["n"].as_str().unwrap_or("")));
            }
            r
        })
        .collect();

    if view == "save" {
        let mut sel = json!({"public": null, "private": null});
        for r in &repos {
            let v = r["v"].as_str().unwrap_or("private").to_string();
            if sel[&v].is_null() {
                sel[&v] = r["n"].clone();
            }
        }
        if let Some(r) = repos.iter().find(|r| r["n"] == o_repo.as_str()) {
            let v = r["v"].as_str().unwrap_or("private").to_string();
            sel[&v] = r["n"].clone();
        }
        let name = proj.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        // 지금 폴더의 저장소 공개 범위에서 시작 (없으면 프라이빗)
        let vis = repos.iter().find(|r| r["n"] == o_repo.as_str()).and_then(|r| r["v"].as_str()).unwrap_or("private").to_string();
        return json!({"skill": "skillbox git", "project": name, "account": acct, "repos": repos, "sel": sel, "vis": vis, "chats": list_chats(&proj), "projectExt": project::ext_installed()});
    }

    // 메인 창
    let mut names: Vec<Value> = repos.iter().map(|r| r["n"].clone()).collect();
    // 둘러보기(다른 저장소 파일 목록)는 같은 프로젝트에서만 유지
    let mut browse = read_json(&sb().join("cache").join("browse.json"));
    if browse["cwd"].as_str() != Some(proj.to_string_lossy().as_ref()) {
        browse = json!({});
    }
    let repo = browse["repo"]
        .as_str()
        .map(String::from)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| if o_repo.is_empty() { names.first().and_then(|n| n.as_str()).unwrap_or("").to_string() } else { o_repo.clone() });
    if !repo.is_empty() && !names.iter().any(|n| n == repo.as_str()) {
        names.insert(0, json!(repo));
    }
    let files: Value = if browse["repo"] == repo.as_str() {
        browse["files"].clone()
    } else if repo == o_repo {
        json!(git(&["ls-files"]).out.lines().take(300).collect::<Vec<_>>())
    } else {
        json!([])
    };

    let inst = installed();
    let mut info = json!({"adrew-project":"프로젝트 가계도","git":"/git 명령·창","codex-duo":"코덱스 모드","codex-duo-code":"코덱스 코딩","codex-duo-art":"코덱스 그림","github-hub":"깃허브 연동·팀","codex-gpt-game-team":"예전 게임팀 방식","dtn-walkframe-making":"걷기 프레임","ponytail":"최소 코드 모드","ponytail-review":"단순화 리뷰"});
    if let Some(m) = d["info"].as_object() {
        for (k, v) in m {
            info[k] = v.clone();
        }
    }
    let sb_list = ["codex-duo", "codex-duo-code", "codex-duo-art", "github-hub", "codex-gpt-game-team", "dtn-walkframe-making", "git", "adrew-project"];
    let mine_own: Vec<String> = inst.keys().filter(|k| !sb_list.contains(&k.as_str())).cloned().collect();
    let folders = if d["folders"].is_array() {
        // 예전에 저장된 목록에도 새 스킬(adrew-project)을 보이게
        let mut f = d["folders"].clone();
        if let Some(a) = f.as_array_mut() {
            for g in a.iter_mut() {
                if g["id"] == "sb" {
                    if let Some(items) = g["items"].as_array_mut() {
                        if !items.iter().any(|x| x == "adrew-project") {
                            items.push(json!("adrew-project"));
                        }
                    }
                }
            }
        }
        f
    } else {
        json!([
            {"id": "acc", "name": "내 계정 스킬", "items": mine_own},
            {"id": "sb", "name": "skillbox-adrew", "items": sb_list},
            {"id": "pt", "name": "ponytail", "items": ["ponytail", "ponytail-review"]}
        ])
    };
    let mine = if d["mine"].is_array() { d["mine"].clone() } else { json!(inst.keys().collect::<Vec<_>>()) };
    let on = if d["on"].is_object() { d["on"].clone() } else { Value::Object(inst.clone()) };
    let team = if d["team"].is_array() {
        d["team"].clone()
    } else {
        json!([{"t": "관리", "c": "violet", "m": [{"n": acct, "r": "관리자", "p": "/ (전체)"}]}])
    };
    let t = read_json(&team_path());
    let team = match t["members"].as_array() {
        Some(ms) if !ms.is_empty() => json!([{"t": "팀원", "c": "violet", "m": ms}]),
        _ => team,
    };
    // 뒤에서 받은 업데이트 안내는 한 번만 보여 준다
    let notice = d["notice"].as_str().unwrap_or("").to_string();
    if !notice.is_empty() {
        edit_json(&data_path(), |m| {
            m.remove("notice");
        });
    }

    json!({
        "account": acct, "team": team, "repos": names, "repo": repo, "files": files,
        "info": info, "folders": folders, "presets": presets(), "presetSrc": "skillbox-adrew/presets",
        "installed": inst, "mine": mine, "on": on,
        "invites": t["invites"].as_array().cloned().unwrap_or_default(),
        "fetch": t["fetch"].clone(),
        "failed": d["failed"].clone(),
        "projectExt": project::ext_installed(),
        "notice": notice
    })
}

/// 프로젝트나 데이터 파일이 바뀌었는지 알아보는 도장
#[tauri::command]
fn stamp(view: Option<String>) -> String {
    // 프로젝트 칸은 자기 파일만, 나머지 칸은 프로젝트 파일을 보지 않는다 (프로젝트를 만질 때 창 전체가 깜빡이지 않게)
    let files = if view.as_deref().map(|v| v.starts_with("project")).unwrap_or(false) {
        let mut f = project::stamp_files();
        f.push(data_path());
        f
    } else {
        vec![sb().join("current.json"), data_path(), team_path(), sb().join("presets.json")]
    };
    let mut s = String::new();
    for f in files {
        let t = fs::metadata(&f)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis())
            .unwrap_or(0);
        s.push_str(&t.to_string());
        s.push('|');
    }
    s
}

// ---------- 버튼이 하는 일 ----------
type R = (bool, String, bool); // (성공, 결과 한 줄, 다시 그리기)

fn do_refresh() -> R {
    let f = git(&["fetch", "--quiet"]);
    let mut fetch = json!({"at": now(), "n": 0, "by": "", "when": "", "where": "", "changed": [], "err": ""});
    if !f.ok {
        fetch["err"] = json!(format!("⚠ 새로고침 실패: {} → 이 폴더가 깃허브와 연결됐는지 확인", first_line(&f.err)));
    } else {
        let n: u64 = git(&["rev-list", "--count", "HEAD..@{u}"]).out.parse().unwrap_or(0);
        if n > 0 {
            let by = git(&["log", "-1", "--format=%an", "@{u}"]).out;
            let when = git(&["log", "-1", "--format=%cd", "--date=format:%H:%M", "@{u}"]).out;
            let changed: Vec<String> = git(&["diff", "--name-only", "HEAD...@{u}"]).out.lines().map(String::from).collect();
            let place = changed.first().map(|p| p.split('/').next().unwrap_or("/").to_string()).unwrap_or_default();
            fetch = json!({"at": now(), "n": n, "by": by, "when": when, "where": place, "changed": changed, "err": ""});
        }
    }
    let inv = gh(&["api", "/user/repository_invitations"]);
    let invites: Vec<Value> = serde_json::from_str::<Value>(&inv.out)
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .map(|i| json!({"id": i["id"], "from": i["inviter"]["login"], "repo": i["repository"]["full_name"]}))
        .collect();
    // 팀원 목록은 깃허브 저장소 협업자(수락한 사람)와 대기 중인 초대로 만든다
    let mut members: Vec<Value> = vec![];
    if let Some((o, r)) = origin() {
        let c = gh(&["api", &format!("repos/{o}/{r}/collaborators")]);
        for m in serde_json::from_str::<Value>(&c.out).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default() {
            let role = match m["role_name"].as_str().unwrap_or("") { "admin" => "관리자", "maintain" => "관리", "write" => "쓰기", _ => "읽기" };
            members.push(json!({"n": m["login"], "r": role, "p": "/ (전체)"}));
        }
        let p = gh(&["api", &format!("repos/{o}/{r}/invitations")]);
        for m in serde_json::from_str::<Value>(&p.out).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default() {
            members.push(json!({"n": m["invitee"]["login"], "r": "초대 대기", "p": "수락 전"}));
        }
    }
    write_json(&team_path(), &json!({"fetch": fetch, "invites": invites, "members": members}));
    refresh_repos();
    let n = fetch["n"].as_u64().unwrap_or(0);
    if !fetch["err"].as_str().unwrap_or("").is_empty() {
        (false, fetch["err"].as_str().unwrap().trim_start_matches("⚠ ").to_string(), true)
    } else if n > 0 {
        (true, format!("새 커밋 {n}건 있어요 · {}", now()), true)
    } else {
        (true, format!("새로고침 완료 · 새 커밋 없음 {}", now()), true)
    }
}

fn do_pull() -> R {
    let o = git(&["pull", "--ff-only"]);
    if o.ok {
        edit_json(&team_path(), |m| {
            if let Some(f) = m.get_mut("fetch") {
                f["n"] = json!(0);
            }
        });
        (true, format!("받기 완료 {}", now()), true)
    } else {
        (false, format!("받기 실패: {} → 내 변경을 먼저 커밋한 뒤 다시", first_line(&o.err)), false)
    }
}

fn do_invite_answer(accept: bool, id: &str) -> R {
    let path = format!("/user/repository_invitations/{id}");
    let o = gh(&["api", "-X", if accept { "PATCH" } else { "DELETE" }, &path]);
    edit_json(&team_path(), |m| {
        if let Some(Value::Array(a)) = m.get_mut("invites") {
            a.retain(|i| i["id"].to_string() != id);
        }
    });
    if o.ok {
        if accept {
            refresh_repos();
        }
        (true, if accept { "초대 수락 · 저장소 목록에 추가했어요".into() } else { "초대 거절했어요".into() }, true)
    } else {
        (false, format!("초대 응답 실패: {}", first_line(&o.err)), true)
    }
}

fn do_invite(id: &str) -> R {
    let Some((o, r)) = origin() else {
        return (false, "이 폴더에 연결된 깃허브 저장소가 없어요 → 저장 창에서 먼저 푸시".into(), false);
    };
    let path = format!("repos/{o}/{r}/collaborators/{id}");
    let x = gh(&["api", "-X", "PUT", &path, "-f", "permission=push"]);
    if x.ok {
        (true, format!("{id} 초대 보냈어요 · 쓰기 권한 (수락하면 ↻ 후 팀원에 보여요)"), false)
    } else {
        (false, format!("초대 실패: {} → 아이디를 확인해 주세요", first_line(&x.err)), false)
    }
}

/// 저장할 곳(계정/저장소)과 이 폴더의 origin을 맞춘다
fn ensure_remote(o: &str, r: &str) -> Result<(), String> {
    match origin() {
        Some((oo, rr)) if oo.eq_ignore_ascii_case(o) && rr.eq_ignore_ascii_case(r) => Ok(()),
        Some((oo, rr)) => Err(format!("이 폴더는 {oo}/{rr}에 연결돼 있어요 → 저장할 곳을 {rr}로 골라 주세요")),
        None => {
            if !project().join(".git").exists() {
                let x = git(&["init"]);
                if !x.ok {
                    return Err(format!("git 시작 실패: {}", first_line(&x.err)));
                }
            }
            let url = format!("https://github.com/{o}/{r}.git");
            let x = git(&["remote", "add", "origin", &url]);
            if x.ok { Ok(()) } else { Err(format!("저장소 연결 실패: {}", first_line(&x.err))) }
        }
    }
}

// ---------- Claude Code 대화 ----------
/// Claude Code가 대화를 저장하는 폴더 이름 규칙: 경로의 영문·숫자 외 글자를 '-'로
fn encode_path(p: &Path) -> String {
    p.to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect()
}
fn chat_files(proj: &Path) -> Vec<PathBuf> {
    let root = home().join(".claude").join("projects");
    let enc = encode_path(proj).to_lowercase();
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(&root) {
        for d in rd.flatten() {
            if d.file_name().to_string_lossy().to_lowercase() != enc {
                continue;
            }
            if let Ok(files) = fs::read_dir(d.path()) {
                for f in files.flatten() {
                    let n = f.file_name().to_string_lossy().to_string();
                    if n.ends_with(".jsonl") && !n.starts_with("agent-") {
                        out.push(f.path());
                    }
                }
            }
        }
    }
    out
}
/// 메시지 하나에서 사람이 읽을 글만 뽑는다 (도구 결과·시스템 꼬리표는 뺀다)
fn msg_text(v: &Value) -> String {
    let c = &v["message"]["content"];
    let mut t = String::new();
    if let Some(s) = c.as_str() {
        t = s.to_string();
    } else if let Some(a) = c.as_array() {
        for p in a {
            if p["type"] == "text" {
                if let Some(x) = p["text"].as_str() {
                    t.push_str(x);
                    t.push('\n');
                }
            }
        }
    }
    let re = Regex::new(r"(?s)<(system-reminder|local-command-[a-z]+|command-[a-z]+)>.*?</[a-z-]+>").unwrap();
    re.replace_all(&t, "").trim().to_string()
}
fn read_chat(path: &Path) -> Vec<(bool, String)> {
    let mut out = Vec::new();
    for line in fs::read_to_string(path).unwrap_or_default().lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
        let ty = v["type"].as_str().unwrap_or("");
        if (ty != "user" && ty != "assistant") || v["isMeta"] == true || v["isSidechain"] == true {
            continue;
        }
        let t = msg_text(&v);
        if !t.is_empty() {
            out.push((ty == "user", t));
        }
    }
    out
}
fn chat_title(path: &Path) -> String {
    for line in fs::read_to_string(path).unwrap_or_default().lines().rev() {
        if let Ok(v) = serde_json::from_str::<Value>(line) {
            if v["type"] == "summary" {
                if let Some(s) = v["summary"].as_str() {
                    return s.chars().take(40).collect();
                }
            }
        }
    }
    read_chat(path)
        .into_iter()
        .find(|(u, _)| *u)
        .map(|(_, t)| t.lines().next().unwrap_or("").chars().take(40).collect())
        .unwrap_or_default()
}
fn list_chats(proj: &Path) -> Vec<Value> {
    let mut items: Vec<(u128, Value)> = chat_files(proj)
        .into_iter()
        .filter_map(|p| {
            let t = fs::metadata(&p).and_then(|m| m.modified()).ok()?;
            let title = chat_title(&p);
            // 진행 상황 요약기(claude -p)가 만든 세션은 사용자의 대화가 아니다
            if title.starts_with("Follow the instructions at the top") {
                return None;
            }
            if title.is_empty() {
                return None;
            }
            let ms = t.duration_since(UNIX_EPOCH).ok()?.as_millis();
            let dt: chrono::DateTime<chrono::Local> = t.into();
            let d = if dt.date_naive() == chrono::Local::now().date_naive() { dt.format("오늘 %H:%M").to_string() } else { dt.format("%m-%d").to_string() };
            let id = p.file_stem()?.to_string_lossy().to_string();
            Some((ms, json!({"id": id, "t": title, "d": d})))
        })
        .collect();
    // 일반 채팅에서 Claude가 넣어 둔 요약 (~/.skillbox/inbox/*.json)
    if let Ok(rd) = fs::read_dir(sb().join("inbox")) {
        for f in rd.flatten() {
            let p = f.path();
            if p.extension().map(|e| e != "json").unwrap_or(true) {
                continue;
            }
            let v = read_json(&p);
            let Some(t) = v["t"].as_str() else { continue };
            let ms = fs::metadata(&p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_millis()).unwrap_or(0);
            let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let d = v["d"].as_str().unwrap_or("").to_string();
            items.push((ms + 1, json!({"id": format!("inbox-{stem}"), "t": format!("채팅 · {t}"), "d": d})));
        }
    }
    items.sort_by(|a, b| b.0.cmp(&a.0));
    items.into_iter().take(8).map(|x| x.1).collect()
}
/// 일반 채팅 요약(inbox)을 PROGRESS.md에 쓰고 커밋한다
fn do_commit_inbox(o: &str, r: &str, id: &str) -> R {
    if let Err(e) = ensure_remote(o, r) {
        return (false, e, false);
    }
    let stem = id.trim_start_matches("inbox-");
    let path = sb().join("inbox").join(format!("{stem}.json"));
    let v = read_json(&path);
    let (Some(title), Some(body)) = (v["t"].as_str(), v["body"].as_str()) else {
        return (false, "채팅 요약 파일을 읽지 못했어요 → 채팅에서 다시 \"진행 상황 커밋해줘\"".into(), true);
    };
    if let Err(e) = write_progress(id, title, body) {
        return (false, format!("PROGRESS.md 쓰기 실패: {e}"), false);
    }
    git(&["add", "-A"]);
    if git(&["diff", "--cached", "--quiet"]).ok {
        return (false, "커밋할 변경이 없어요 → 파일을 고친 뒤 다시".into(), false);
    }
    let x = git(&["commit", "-m", title, "-m", body]);
    if x.ok {
        let done = sb().join("inbox").join("done");
        let _ = fs::create_dir_all(&done);
        let _ = fs::rename(&path, done.join(format!("{stem}.json")));
        (true, format!("커밋 완료 {} · {}", now(), title), true)
    } else {
        (false, format!("커밋 실패: {} → 커밋 이름·이메일을 확인", first_line(&x.err)), false)
    }
}
/// 컴퓨터에 깔린 Claude Code 명령(claude) 찾기
fn claude_cmd() -> Option<(String, Vec<String>)> {
    let local = home().join(".local").join("bin").join(if cfg!(windows) { "claude.exe" } else { "claude" });
    if local.exists() {
        return Some((local.to_string_lossy().to_string(), vec![]));
    }
    if run(&home(), "claude", &["--version"]).ok {
        return Some(("claude".into(), vec![]));
    }
    #[cfg(windows)]
    if run(&home(), "cmd", &["/C", "claude", "--version"]).ok {
        return Some(("cmd".into(), vec!["/C".into(), "claude".into()]));
    }
    None
}
/// 대화 기록을 Claude Code(헤드리스)로 요약. 첫 줄 = 커밋 제목, 나머지 = "- " 목록
fn summarize(transcript: &str) -> Option<(String, String)> {
    use std::io::Write;
    let (prog, pre) = claude_cmd()?;
    let input = format!(
        "아래는 개발 대화 기록이다. 이 대화에서 실제로 진행된 작업을 한국어로 정리해라.\n\
         형식(이것만 출력, 다른 말 금지):\n1줄: 커밋 제목 (50자 이내, 무엇을 했는지)\n\
         다음 줄부터: '- '로 시작하는 3~6줄 (한 일, 정한 것, 남은 일 순서)\n\n=== 대화 기록 ===\n{transcript}"
    );
    let mut args: Vec<String> = pre;
    args.extend(["-p".into(), "Follow the instructions at the top of the input.".into(), "--model".into(), "haiku".into()]);
    let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let mut child = cmd(&project(), &prog, &arg_refs)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    child.stdin.take()?.write_all(input.as_bytes()).ok()?;
    let start = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed().as_secs() < 150 => std::thread::sleep(std::time::Duration::from_millis(300)),
            _ => {
                let _ = child.kill();
                return None;
            }
        }
    }
    let out = child.wait_with_output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let title = lines.next()?.trim_start_matches(['#', ' ', '*']).chars().take(60).collect::<String>();
    let body: Vec<String> = lines.filter(|l| l.starts_with('-')).map(String::from).collect();
    if title.is_empty() || body.is_empty() {
        return None;
    }
    Some((title, body.join("\n")))
}
/// 대화 진행 상황을 PROGRESS.md에 적는다 (같은 대화는 덮어씀, 최신이 위)
fn write_progress(id: &str, title: &str, body: &str) -> Result<(), String> {
    let path = project().join("PROGRESS.md");
    let old = fs::read_to_string(&path).unwrap_or_default();
    let inbox = id.starts_with("inbox-");
    let short: String = if inbox { id.to_string() } else { id.chars().take(8).collect() };
    let label = if inbox { "일반 채팅".to_string() } else { format!("Claude Code 대화 {short}") };
    let block = format!(
        "<!-- skillbox:chat:{short} -->\n## {title}\n_{}_ · {label}\n\n{body}\n<!-- /skillbox:chat:{short} -->",
        chrono::Local::now().format("%Y-%m-%d %H:%M")
    );
    let re = Regex::new(&format!(r"(?s)<!-- skillbox:chat:{} -->.*?<!-- /skillbox:chat:{} -->\n*", regex::escape(&short), regex::escape(&short))).unwrap();
    let rest = re.replace(&old, "").to_string();
    let rest = rest.trim_start_matches("# 진행 상황").trim_start().to_string();
    let new = format!("# 진행 상황\n\n{block}\n\n{}", rest);
    fs::write(&path, new.trim_end().to_string() + "\n").map_err(|e| e.to_string())
}

fn do_commit_chat(o: &str, r: &str, id: &str) -> R {
    if let Err(e) = ensure_remote(o, r) {
        return (false, e, false);
    }
    let Some(path) = chat_files(&project()).into_iter().find(|p| p.file_stem().map(|s| s == id).unwrap_or(false)) else {
        return (false, "고른 대화를 찾지 못했어요 → 창을 닫았다 다시 열어 주세요".into(), false);
    };
    let msgs = read_chat(&path);
    if msgs.is_empty() {
        return (false, "대화 내용이 비어 있어요".into(), false);
    }
    // 최근 대화 위주로 4만 자까지
    let mut parts: Vec<String> = Vec::new();
    let mut total = 0;
    for (u, t) in msgs.iter().rev() {
        let t: String = t.chars().take(800).collect();
        let line = format!("{}: {}", if *u { "사용자" } else { "Claude" }, t);
        total += line.len();
        if total > 40_000 {
            break;
        }
        parts.push(line);
    }
    parts.reverse();
    let (title, body, ai) = match summarize(&parts.join("\n\n")) {
        Some((t, b)) => (t, b, true),
        None => {
            // Claude Code 명령이 없거나 실패하면: 사용자 요청 목록으로 정리
            let reqs: Vec<String> = msgs.iter().filter(|(u, _)| *u).rev().take(6).collect::<Vec<_>>().into_iter().rev()
                .map(|(_, t)| format!("- {}", t.lines().next().unwrap_or("").chars().take(80).collect::<String>()))
                .collect();
            (format!("대화 정리: {}", chat_title(&path)), reqs.join("\n"), false)
        }
    };
    if let Err(e) = write_progress(id, &title, &body) {
        return (false, format!("PROGRESS.md 쓰기 실패: {e}"), false);
    }
    git(&["add", "-A"]);
    if git(&["diff", "--cached", "--quiet"]).ok {
        return (false, "커밋할 변경이 없어요 → 파일을 고친 뒤 다시".into(), false);
    }
    let x = git(&["commit", "-m", &title, "-m", &body]);
    if x.ok {
        (true, format!("커밋 완료 {} · {}{}", now(), title, if ai { "" } else { " (요청 목록으로 정리)" }), false)
    } else {
        (false, format!("커밋 실패: {} → 커밋 이름·이메일을 확인", first_line(&x.err)), false)
    }
}

fn do_commit(o: &str, r: &str) -> R {
    if let Err(e) = ensure_remote(o, r) {
        return (false, e, false);
    }
    git(&["add", "-A"]);
    if git(&["diff", "--cached", "--quiet"]).ok {
        return (false, "커밋할 변경이 없어요 → 파일을 고친 뒤 다시".into(), false);
    }
    let names: Vec<String> = git(&["diff", "--cached", "--name-only"]).out.lines().map(String::from).collect();
    let head: Vec<&str> = names.iter().take(3).map(|s| s.rsplit('/').next().unwrap_or(s)).collect();
    let more = if names.len() > 3 { format!(" 외 {}개", names.len() - 3) } else { String::new() };
    let msg = format!("작업 저장: {}{}", head.join(", "), more);
    let x = git(&["commit", "-m", &msg]);
    if x.ok {
        (true, format!("커밋 완료 {}", now()), false)
    } else {
        (false, format!("커밋 실패: {} → 커밋 이름·이메일을 확인", first_line(&x.err)), false)
    }
}

fn do_push(o: &str, r: &str) -> R {
    if let Err(e) = ensure_remote(o, r) {
        return (false, e, false);
    }
    if !git(&["rev-parse", "--verify", "HEAD"]).ok {
        return (false, "아직 커밋이 없어요 → 먼저 커밋".into(), false);
    }
    let x = git(&["push", "-u", "origin", "HEAD"]);
    if x.ok {
        refresh_repos();
        let _ = fs::remove_file(sb().join("cache").join("browse.json"));
        (true, format!("푸시 완료 {}", now()), true)
    } else if x.err.contains("fetch first") || x.err.contains("non-fast-forward") || x.err.contains("rejected") {
        (false, "원격에 새 커밋이 있어요 → 팀원·폴더 창 ↻ 후 받기, 그다음 푸시".into(), false)
    } else if x.err.contains("not found") || x.err.contains("does not exist") {
        (false, format!("{o}/{r} 저장소가 깃허브에 없어요 → + 저장소 추가로 만들기"), false)
    } else {
        (false, format!("푸시 실패: {}", first_line(&x.err)), false)
    }
}

fn do_new_repo(name: &str, vis: &str) -> R {
    let flag = if vis == "public" { "--public" } else { "--private" };
    let x = gh(&["repo", "create", name, flag]);
    if x.ok {
        refresh_repos();
        (true, format!("저장소 {name} 만들었어요 ({})", if vis == "public" { "퍼블릭" } else { "프라이빗" }), true)
    } else {
        (false, format!("저장소 만들기 실패: {}", first_line(&x.err)), false)
    }
}

/// 깃허브 저장소의 폴더 하나만 받아서 dest로 복사한다 (sparse clone)
fn sparse_copy(full: &str, path: &str, dest: &Path) -> Result<(), String> {
    let tmp = sb().join("tmp").join(format!("sp-{}", chrono::Local::now().format("%H%M%S%3f")));
    let _ = fs::create_dir_all(tmp.parent().unwrap());
    let url = format!("https://github.com/{full}.git");
    let tmp_s = tmp.to_string_lossy().to_string();
    let a = run(&sb(), "git", &["clone", "--depth", "1", "--filter=blob:none", "--sparse", &url, &tmp_s]);
    if !a.ok {
        return Err(first_line(&a.err));
    }
    let b = run(&tmp, "git", &["sparse-checkout", "set", "--no-cone", path]);
    if !b.ok {
        return Err(first_line(&b.err));
    }
    let src = tmp.join(path);
    if !src.exists() {
        let _ = fs::remove_dir_all(&tmp);
        return Err(format!("{path} 폴더를 찾지 못했어요"));
    }
    copy_dir(&src, dest).map_err(|e| e.to_string())?;
    let _ = fs::remove_dir_all(&tmp);
    Ok(())
}
fn copy_dir(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for e in fs::read_dir(src)? {
        let e = e?;
        let to = dst.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_dir(&e.path(), &to)?;
        } else {
            fs::copy(e.path(), to)?;
        }
    }
    Ok(())
}

fn do_use(n: &str) -> R {
    // 어느 저장소의 스킬인지: ponytail 계열은 원저작자 저장소, 나머지는 skillbox-adrew
    let full = if n.starts_with("ponytail") { "DietrichGebert/ponytail" } else { SKILL_REPO };
    let dest = home().join(".claude").join("skills").join(n);
    let res = sparse_copy(full, &format!("skills/{n}"), &dest);
    let ok = res.is_ok() && dest.join("SKILL.md").exists();
    edit_json(&data_path(), |m| {
        let failed = m.entry("failed").or_insert(json!({}));
        if !failed.is_object() {
            *failed = json!({});
        }
        if ok {
            failed.as_object_mut().unwrap().remove(n);
            let on = m.entry("on").or_insert(json!({}));
            if on.is_object() {
                on[n] = json!(1);
            }
        } else {
            failed[n] = json!(format!("⚠ 설치 실패 → 인터넷·깃허브 로그인 확인 후 다시 ⬇"));
        }
    });
    if ok {
        (true, format!("{n} 설치 완료"), true)
    } else {
        (false, format!("{n} 설치 실패: {}", res.err().unwrap_or_else(|| "SKILL.md가 없어요".into())), true)
    }
}

fn do_preset(save: bool, name: &str, list: &str) -> R {
    let mut p = presets();
    if save {
        let items: Vec<&str> = list.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
        p[name] = json!(items);
    } else if let Some(m) = p.as_object_mut() {
        m.remove(name);
    }
    write_json(&sb().join("presets.json"), &p);
    (true, format!("프리셋 {name} {}", if save { "저장" } else { "삭제" }), true)
}

fn do_apply(on: &str, off: &str) -> R {
    let split = |s: &str| -> Vec<String> {
        s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty() && x != "없음").collect()
    };
    let (a, b) = (split(on), split(off));
    let block = format!(
        "<!-- skillbox:skills -->\n## 사용할 스킬 (skillbox)\n- 켜기: {}\n- 끄기: {}\n<!-- /skillbox:skills -->",
        if a.is_empty() { "없음".into() } else { a.join(", ") },
        if b.is_empty() { "없음".into() } else { b.join(", ") }
    );
    let path = project().join("CLAUDE.md");
    let old = fs::read_to_string(&path).unwrap_or_default();
    let re = Regex::new(r"(?s)<!-- skillbox:skills -->.*?<!-- /skillbox:skills -->").unwrap();
    let new = if re.is_match(&old) {
        re.replace(&old, block.as_str()).to_string()
    } else if old.trim().is_empty() {
        block + "\n"
    } else {
        format!("{}\n\n{}\n", old.trim_end(), block)
    };
    if let Err(e) = fs::write(&path, new) {
        return (false, format!("CLAUDE.md 쓰기 실패: {e}"), false);
    }
    edit_json(&data_path(), |m| {
        let mut o = Map::new();
        for x in &a {
            o.insert(x.clone(), json!(1));
        }
        m.insert("on".into(), Value::Object(o));
    });
    (true, format!("적용했어요 · ON: {}", if a.is_empty() { "없음".into() } else { a.join(", ") }), true)
}

fn do_get_folder(full: &str, path: &str) -> R {
    let dest = project().join(path);
    match sparse_copy(full, path, &dest) {
        Ok(_) => (true, format!("{path} → {}", dest.display()), false),
        Err(e) => (false, format!("받기 실패: {e}"), false),
    }
}

fn do_get_file(full: &str, path: &str) -> R {
    let api = format!("repos/{full}/contents/{path}");
    let o = cmd(&project(), "gh", &["api", &api, "-H", "Accept: application/vnd.github.raw"]).output();
    match o {
        Ok(o) if o.status.success() => {
            let dest = project().join(path);
            if let Some(d) = dest.parent() {
                let _ = fs::create_dir_all(d);
            }
            match fs::write(&dest, &o.stdout) {
                Ok(_) => (true, format!("{path} → {}", dest.display()), false),
                Err(e) => (false, format!("저장 실패: {e}"), false),
            }
        }
        Ok(o) => (false, format!("받기 실패: {}", first_line(&String::from_utf8_lossy(&o.stderr))), false),
        Err(e) => (false, format!("받기 실패: {e} → gh 설치 확인"), false),
    }
}

fn do_browse(full: &str, repo: &str) -> R {
    let api = format!("repos/{full}/git/trees/HEAD?recursive=1");
    let o = gh(&["api", &api, "-q", ".tree[] | select(.type==\"blob\") | .path"]);
    if !o.ok {
        return (false, format!("파일 목록 실패: {}", first_line(&o.err)), false);
    }
    let files: Vec<&str> = o.out.lines().take(300).collect();
    let same = origin().map(|(o, r)| format!("{o}/{r}").eq_ignore_ascii_case(full)).unwrap_or(false);
    let v = if same { json!({}) } else { json!({"repo": repo, "files": files, "cwd": project().to_string_lossy()}) };
    write_json(&sb().join("cache").join("browse.json"), &v);
    (true, format!("{repo} 파일 목록 불러옴"), true)
}

/// 창이 직접 못 하는 요청은 클립보드에 넣어 Claude Code에 붙여넣게 한다
fn to_clipboard(text: &str) -> R {
    match arboard::Clipboard::new().and_then(|mut c| c.set_text(text.to_string())) {
        Ok(_) => (true, "복사했어요 → Claude Code 입력창에 붙여넣어 주세요".into(), false),
        Err(e) => (false, format!("클립보드 실패: {e}"), false),
    }
}

fn ontop_path() -> PathBuf {
    sb().join("ontop-off")
}
/// 창을 늘 위에 둘지 (끄면 ~/.skillbox/ontop-off 파일로 기억)
#[tauri::command]
fn set_top(app: AppHandle, on: bool) -> bool {
    if on {
        let _ = fs::remove_file(ontop_path());
    } else {
        let _ = fs::write(ontop_path(), "off");
    }
    for l in ["main", "save", "project"] {
        if let Some(w) = app.get_webview_window(l) {
            let _ = w.set_always_on_top(on);
        }
    }
    on
}
#[tauri::command]
fn get_top() -> bool {
    !ontop_path().exists()
}
/// 프로젝트 칸 디자인(adrew-project 스킬 안의 ui/project.html). 스킬이 없으면 빈 글
#[tauri::command]
fn ext_html() -> String {
    project::ext_html()
}

#[tauri::command]
async fn handle(app: AppHandle, text: String) -> Value {
    if text.trim().starts_with("/project big") {
        show(&app, "project");
        return json!({"ok": true, "msg": "프로젝트 창을 열었어요", "reload": false});
    }
    let t = text.trim().to_string();
    let mut v = handle_sync(text);
    // 프로젝트 칸의 명령은 칸을 새로 불러오지 않고 새 데이터만 돌려준다 (깜빡임 없음)
    if t.starts_with("/project ") && !t.starts_with("/project note") {
        v["reload"] = json!(false);
        v["data"] = project::load_project(false);
    }
    v
}
fn handle_sync(text: String) -> Value {
    let t = text.trim();
    let c = |re: &str| Regex::new(re).unwrap().captures(t);
    let (ok, msg, reload) = if let Some(m) = c(r"(?s)^/project save (\S+) ([^\n]*)\n(.+)$") {
        project::do_save(&m[1], m[2].trim(), &m[3])
    } else if let Some(m) = c(r"^/project open ([A-Za-z0-9-]+/[A-Za-z0-9._-]+)$") {
        project::do_open(&m[1])
    } else if let Some(m) = c(r"^/project new ([A-Za-z0-9._-]+) (private|friends|public)(?: ([A-Za-z0-9,-]+))?$") {
        project::do_new(&m[1], &m[2], m.get(3).map(|x| x.as_str()).unwrap_or(""))
    } else if let Some(m) = c(r"^/project note (\S+)$") {
        project::do_note(&m[1])
    } else if let Some(m) = c(r"^/project hide ([A-Za-z0-9-]+/[A-Za-z0-9._-]+)$") {
        project::do_hide(&m[1])
    } else if t.starts_with("/project drive setup") {
        project::drive_setup()
    } else if t.starts_with("/project drive refresh") {
        project::drive_refresh()
    } else if t.starts_with("/project drive upload") {
        project::drive_upload()
    } else if t.starts_with("/project drive getall") {
        project::drive_get("*")
    } else if let Some(m) = c(r"^/project drive get (.+)$") {
        project::drive_get(m[1].trim())
    } else if let Some(m) = c(r"^/project drive open (.+)$") {
        project::drive_open(m[1].trim())
    } else if let Some(m) = c(r"^/project drive web (\S+)$") {
        project::drive_web(&m[1])
    } else if let Some(m) = c(r"^/project drive rm (.+)$") {
        project::drive_rm(m[1].trim())
    } else if t.starts_with("/project pull") {
        project::do_pull()
    } else if t.starts_with("/git refresh") {
        do_refresh()
    } else if t.starts_with("/git pull") {
        do_pull()
    } else if let Some(m) = c(r"^/git invite (accept|decline) (\d+)") {
        do_invite_answer(&m[1] == "accept", &m[2])
    } else if let Some(m) = c(r"^/git invite ([A-Za-z0-9-]+)$") {
        do_invite(&m[1])
    } else if let Some(m) = c(r"^/git commit --repo ([^/\s]+)/([\w.-]+) --chat ([\w-]+)") {
        if m[3].starts_with("inbox-") { do_commit_inbox(&m[1], &m[2], &m[3]) } else { do_commit_chat(&m[1], &m[2], &m[3]) }
    } else if let Some(m) = c(r"^/git (commit|push) --repo ([^/\s]+)/([\w.-]+)") {
        if &m[1] == "commit" { do_commit(&m[2], &m[3]) } else { do_push(&m[2], &m[3]) }
    } else if let Some(m) = c(r"^/git new ([\w.-]+) (public|private)") {
        do_new_repo(&m[1], &m[2])
    } else if let Some(m) = c(r"^/git use ([\w.-]+)") {
        do_use(&m[1])
    } else if let Some(m) = c(r#"^/git preset save "(.+)": (.*)$"#) {
        do_preset(true, &m[1], &m[2])
    } else if let Some(m) = c(r#"^/git preset delete "(.+)""#) {
        do_preset(false, &m[1], "")
    } else if let Some(m) = c(r"^이 프로젝트 스킬 설정 적용 — 켜기: (.*) / 끄기: (.*)$") {
        do_apply(&m[1], &m[2])
    } else if let Some(m) = c(r"^깃허브 ([^/\s]+/[\w.-]+)의 (.+) 폴더 가져와줘") {
        do_get_folder(&m[1], &m[2])
    } else if let Some(m) = c(r"^깃허브 ([^/\s]+/[\w.-]+)의 (.+) 파일 받아줘") {
        do_get_file(&m[1], &m[2])
    } else if let Some(m) = c(r"^폴더 탭에 ([^/\s]+)/([\w.-]+) 저장소 파일 목록 보여줘") {
        let key = if m[1].eq_ignore_ascii_case(&account()) { m[2].to_string() } else { format!("{}/{}", &m[1], &m[2]) };
        do_browse(&format!("{}/{}", &m[1], &m[2]), &key)
    } else {
        let r = to_clipboard(t);
        return json!({"ok": r.0, "msg": r.1, "reload": false, "sent": r.0});
    };
    json!({"ok": ok, "msg": msg, "reload": reload})
}

// ---------- 창 ----------
/// 창이 지금 연결된 모니터 밖에 있으면(모니터를 뺀 뒤 등) 가운데로 옮긴다
fn keep_on_screen(w: &tauri::WebviewWindow) {
    let (Ok(pos), Ok(size), Ok(mons)) = (w.outer_position(), w.outer_size(), w.available_monitors()) else { return };
    // 창 위쪽 가운데(제목 줄)가 어느 모니터에라도 보이면 그대로 둔다
    let (cx, cy) = (pos.x + size.width as i32 / 2, pos.y + 16);
    let visible = mons.iter().any(|m| {
        let (mp, ms) = (m.position(), m.size());
        cx >= mp.x && cx < mp.x + ms.width as i32 && cy >= mp.y && cy < mp.y + ms.height as i32
    });
    if !visible {
        let _ = w.center();
    }
}

fn show(app: &AppHandle, label: &str) {
    if let Some(w) = app.get_webview_window(label) {
        keep_on_screen(&w);
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn main() {
    // 점검용: skillbox-git-window --data main|save  /  --do "<명령>"  (창 없이 결과만 출력)
    let args: Vec<String> = std::env::args().collect();
    // 훅용: --hook start <세션> <폴더> / --hook prompt <세션>  (창 없이 결과만, ASCII JSON)
    if args.len() > 1 && args[1] == "--chat-sync" {
        project::chat_sync();
        return;
    }
        if args.len() > 3 && args[1] == "--hook" {
        project::hook(&args[2], &args[3], args.get(4).map(|s| s.as_str()));
        return;
    }
    if args.len() > 2 && (args[1] == "--data" || args[1] == "--do" || args[1] == "--stamp") {
        let v = if args[1] == "--data" { load_data(args[2].clone()) } else if args[1] == "--stamp" { json!(stamp(Some(args[2].clone()))) } else { handle_sync(args[2].clone()) };
        println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
        return;
    }
    tauri::Builder::default()
        // 두 번째로 실행되면(훅·/git) 새로 띄우지 않고 기존 창을 보여준다
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            show(app, if argv.iter().any(|a| a == "--save") { "save" } else { "main" });
        }))
        .invoke_handler(tauri::generate_handler![load_data, handle, stamp, ext_html, set_top, get_top])
        .setup(|app| {
            for l in ["main", "save", "project"] {
                if let Some(w) = app.get_webview_window(l) {
                    keep_on_screen(&w);
                    if ontop_path().exists() {
                        let _ = w.set_always_on_top(false);
                    }
                }
            }
            let main_i = MenuItem::with_id(app, "main", "메인 창", true, None::<&str>)?;
            let save_i = MenuItem::with_id(app, "save", "저장 창", true, None::<&str>)?;
            let proj_i = MenuItem::with_id(app, "project", "프로젝트 창", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "끝내기", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&main_i, &save_i, &proj_i, &quit_i])?;
            let mut tray = TrayIconBuilder::new().menu(&menu).tooltip("skillbox git");
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.on_menu_event(|app, e| match e.id.as_ref() {
                "quit" => app.exit(0),
                id => show(app, id),
            })
            .build(app)?;
            if std::env::args().any(|a| a == "--save") {
                show(app.handle(), "save");
            }
            Ok(())
        })
        .on_window_event(|w, e| {
            // X를 누르면 끄지 않고 숨긴다 (트레이 아이콘에서 다시 열기)
            if let WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close();
                let _ = w.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("skillbox git 창을 시작하지 못했어요");
}
