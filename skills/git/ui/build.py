"""main.html·thread-save.html → dist/<name>.js (jsDelivr로 불러 쓰는 위젯 코드).

원본 HTML이 디자인의 기준이다. 고친 뒤 `python skills/git/ui/build.py`를 돌린다.
dist JS 하나가 CSS와 마크업을 <div id="sb-git">에 넣고 위젯 코드를 실행한다.
채팅에서 Claude가 쓰는 것은 <div> + var DATA 한 줄 + <script src> 뿐이다.
"""
import json
import pathlib
import re

UI = pathlib.Path(__file__).parent
DIST = UI / "dist"


def _esc(c: str) -> str:
    n = ord(c)
    if n <= 0xFFFF:
        return "\\u%04x" % n
    n -= 0x10000
    return "\\u%04x\\u%04x" % (0xD800 + (n >> 10), 0xDC00 + (n & 0x3FF))


def build(name: str) -> int:
    s = (UI / f"{name}.html").read_text(encoding="utf-8")
    # 파일로 열 때만 쓰는 기본값·아이콘 대체 블록은 채팅에서 필요 없다
    a = s.index("<!-- 파일로")
    b = s.index("</script>", a) + len("</script>")
    s = s[:a] + s[b:]
    styles = re.findall(r"<style>(.*?)</style>", s, re.S)
    scripts = re.findall(r"<script>(.*?)</script>", s, re.S)
    markup = re.sub(r"<style>.*?</style>|<script>.*?</script>|<h2 class=\"sr-only\">.*?</h2>", "", s, flags=re.S).strip()
    code = "\n".join(scripts)
    # 예시 DATA는 빼고, 채팅에서 먼저 정의한 DATA를 쓴다
    m = re.search(r"var DATA=\{.*?\};\n", code, re.S)
    if not m:
        raise SystemExit(f"{name}: var DATA 줄을 찾지 못함")
    code = code[: m.start()] + code[m.end():]
    # 채팅 호스트가 인라인 스크립트를 함수 안에서 돌리면 `var DATA`가 전역이 안 된다 → window.DATA로 받는다.
    # 이 파일이 함수 안에서 실행돼도 onclick="fn()"이 동작하게 함수들을 window에 건다.
    names = sorted(set(re.findall(r"(?:^|[;}\n])function ([A-Za-z_$][\w$]*)\(", code)))
    code = (
        "var DATA=window.DATA||{};\n" + code + "\n"
        + "".join(f"typeof {n}==='function'&&(window.{n}={n});" for n in names) + "\n"
    )
    css = "\n".join(x.strip() for x in styles)
    out = (
        "(function(){var R=document.getElementById('sb-git');"
        "var st=document.createElement('style');st.textContent=" + json.dumps(css, ensure_ascii=False) + ";"
        "document.head.appendChild(st);R.innerHTML=" + json.dumps(markup, ensure_ascii=False) + ";})();\n"
        + code + "\n"
    )
    # 문자셋이 없이 불러와도 깨지지 않게 ASCII만 남긴다 (한글은 \uXXXX)
    out = "".join(c if ord(c) < 128 else _esc(c) for c in out)
    DIST.mkdir(exist_ok=True)
    (DIST / f"{name}.js").write_text(out, encoding="ascii", newline="\n")
    return len(out.encode())


def sync_mod() -> None:
    """skillbox-git 플러그인에도 git 스킬을 넣는다: /plugin 두 줄로 모드와 스킬이 함께 깔린다."""
    import shutil

    src = UI.parent
    dst = UI.parents[2] / "mod" / "skillbox-git" / "skills" / "git"
    if dst.exists():
        shutil.rmtree(dst)
    (dst / "ui" / "dist").mkdir(parents=True)
    for rel in ("SKILL.md", "reference.md", "ui/main.html", "ui/thread-save.html",
                "ui/dist/main.js", "ui/dist/thread-save.js"):
        shutil.copyfile(src / rel, dst / rel)
    # 창 앱 실행기: 플러그인 SessionStart 훅이 부른다
    scripts = dst.parents[1] / "scripts"
    scripts.mkdir(exist_ok=True)
    shutil.copyfile(UI.parents[2] / "window" / "launch.ps1", scripts / "launch.ps1")
    # adrew-project: 메시지마다 직계 md를 넣는 훅 (스킬이 없으면 바로 끝남)
    shutil.copyfile(UI.parents[2] / "window" / "hook.ps1", scripts / "hook.ps1")
    print("synced", dst)


def pin_cdn() -> str:
    """SKILL.md의 jsDelivr 주소를 지금 버전 태그(@v1.2.3)로 고정한다. @main은 최대 12시간 캐시돼 옛 코드가 뜬다."""
    root = UI.parents[2]
    ver = json.loads((root / ".claude-plugin" / "plugin.json").read_text(encoding="utf-8"))["version"]
    p = UI.parent / "SKILL.md"
    s = p.read_text(encoding="utf-8")
    s2 = re.sub(r"(cdn\.jsdelivr\.net/gh/adrew2880-collab/skillbox-adrew)@[^/]+/", rf"\1@v{ver}/", s)
    if s2 != s:
        p.write_text(s2, encoding="utf-8", newline="")
    return ver


if __name__ == "__main__":
    for n in ("main", "thread-save"):
        print(n, build(n), "bytes")
    print("cdn pinned to v" + pin_cdn())
    sync_mod()
