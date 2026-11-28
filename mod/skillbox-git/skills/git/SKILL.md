---
name: 'git'
description: '"/git" 명령어 모음. "/git command"로 목록을 보고, /git new·open·list·status·update·commit·commit-at·push·push-at·sync·auto·skill 등으로 깃허브 프로젝트를 만들고 연결하고 커밋·푸시(예약 포함)한다. 자세한 규칙은 github-hub 스킬을 따른다.'
---

# /git 명령어

사용자가 `/git <명령> [인자]`라고 치면 아래 표대로 실행한다. 세부 규칙(안전, 연동, 팀, 스킬 배포)은 `github-hub` 스킬을 따른다.
- **명령 이름:** 한국어로 말해도 같은 명령으로 받는다. 예: "깃 상태 보여줘" → `/git status`.
- **보고:** 3줄 이내로, 쉬운 말로 한다.

## 0. 처음 쓸 때 (한 문장 불러오기, BRIEF v2 A~E)
사용자가 **"Skillbox_adrew의 git스킬 불러와줘"** 한 문장만 보내도 아래를 끝까지 자동으로 한다. 계정이 어디든 같다.

**빠르게 (Code 탭, 목표: 첫 설치 1분 · 설치된 계정 5초):** 연결 확인과 창 데이터는 Bash 명령 **한 번**으로 한다. 도구 호출마다 몇 초씩 드니 나눠 실행하지 않는다. Claude는 `~/.claude/skills`에 스킬을 직접 내려받지 않는다(자동 모드의 안전 검사가 막는다). 패널(모드) 설치는 아래 **자동 설치**가 사용자 설정 파일 1곳에 두 칸을 더해서 한다.
```bash
B=~/.skillbox; mkdir -p $B/cache; grep -q '"guided":true' $B/config.json 2>/dev/null && G=yes || G=no; A=$(gh api user -q .login 2>/dev/null || echo NONE); if [ "$A" != NONE ]; then R=$(gh repo list --limit 30 --json name,visibility,pushedAt --jq '[.[]|{n:.name,v:(.visibility|ascii_downcase),d:.pushedAt[0:10]}]' 2>/dev/null || echo '[]'); printf '{"account":"%s","guided":true}\n' "$A" > $B/config.json; printf '{"account":"%s","repos":%s}\n' "$A" "$R" > $B/cache/data.json; fi; E=no; grep -q '"skillbox-git@adrew-codex-duo": *true' ~/.claude/settings.json 2>/dev/null && E=yes; I=no; grep -qs 'skillbox-git@adrew-codex-duo' ~/.claude/plugins/installed_plugins.json && I=yes; if [ -f $B/mod ] && [ $I = yes ]; then M=yes; elif [ $E = yes ] || [ $I = yes ]; then M=pending; else M=no; fi; echo "ACCOUNT=$A MOD=$M GUIDED=$G"
```
- **이미 설정된 계정(목표 5초):** 위 명령 전에 아무것도 읽지 않는다. 대화에 `~/.skillbox/config.json` 내용이 이미 보이거나 사용자가 `/git`을 쳤으면 명령도 돌리지 않는다. Code 탭 `/git`은 모드가 모델 없이 바로 창을 연다. 한 문장 불러오기가 다시 오면 위 명령 1번만 돌리고(`MOD=yes`면 data.json만 새로 써짐) 4줄 없이 `깃 창 준비됐어요 (계정 <아이디>)` 한 줄로 끝낸다. `GUIDED=yes`면 4줄은 다시 보여 주지 않는다.
- `ACCOUNT=NONE` → 1번의 `gh auth login --web`, 끝나면 같은 명령을 한 번 더.
- `MOD=yes` → 패널이 이미 있다. 위젯 없이 4번(또는 `GUIDED=yes`면 한 줄)으로 끝.
- `MOD=pending` → 설정에 켜져 있거나 플러그인이 받아졌는데, 모드가 아직 한 번도 돌지 않았다(`~/.skillbox/mod`는 모드가 켜질 때만 생긴다). 새로 받은 플러그인은 다음 세션·새로고침부터 올라온다. `✓ 설치 준비됐어요 → 앱 새로고침(Ctrl+R) 후 /git` 한 줄 + 이번 세션은 **위젯**(3번 대체 화면)을 띄운다.
- `MOD=no` → **자동 설치**(아래). 설치 뒤에도 이번 세션은 위젯을 띄운다.

**자동 설치 (Code 탭, `MOD=no`일 때 한 번):**
1. AskUserQuestion 한 번: 질문 `깃 패널 설치할게요 (설정 파일 1곳 수정)`, 선택 `예`(먼저) / `아니요`. 다른 말은 붙이지 않는다.
2. `예`면 `~/.claude/settings.json`을 Read로 읽고(없으면 `{}`), 같은 폴더에 `settings.json.bak-skillbox` 백업을 만든 뒤, **기존 값은 하나도 지우지 않고** 두 칸만 합쳐서 Write한다:
```json
"extraKnownMarketplaces": { "adrew-codex-duo": { "source": { "source": "github", "repo": "adrew2880-collab/skillbox-adrew" } } },
"enabledPlugins": { "skillbox-git@adrew-codex-duo": true }
```
   - 이미 다른 마켓플레이스·플러그인이 있으면 그 객체 안에 키 하나씩만 더한다. JSON이 깨져 있으면 고치지 말고 3번으로.
   - 사용자 범위(`~/.claude/settings.json`)라 어느 폴더·새 세션에서도 켜진다. 프로젝트 `.claude/settings.json`에는 쓰지 않는다(그 폴더에서만 되고 폴더 신뢰가 필요하다).
3. 안내는 한 줄만: `✓ 설치 준비됐어요 → 앱 새로고침(Ctrl+R) 후 /git`. 새 세션이 시작될 때 Claude Code가 깃허브에서 플러그인을 받아 패널(탭 3개)을 띄운다. 이번 세션은 위젯(3번 대체 화면)을 바로 띄운다.
4. **대체 안내(자동이 안 될 때만):** `아니요`를 골랐거나, 설정 파일 쓰기가 막혔거나, 새로고침 뒤에도 `MOD=pending`이 남으면 그때만 `⚠️ 자동 설치가 안 됐어요 → 아래 두 줄을 한 번에 붙여 넣기`와 코드 블록 하나:
```
/plugin marketplace add adrew2880-collab/skillbox-adrew
/plugin install skillbox-git@adrew-codex-duo
```
- 그다음 바로 3번과 4번을 **한 답**에 끝낸다. 확인 질문은 하지 않는다.

**저장 위치 (Code 탭):** 메모리 대신 파일을 쓴다.
- `~/.skillbox/config.json`: `{"account": "<깃허브 아이디>", "guided": true}`. 계정과 "안내함" 표시.
- `~/.skillbox/cache/data.json`: 창 데이터. 모양은 6절 `DATA`와 같다(`account, team, repos, repo, files, info, folders, presets, installed, on, errors`). 빠진 칸은 모드가 기본값을 쓴다. 모드가 3초마다 바뀐 것을 보고 탭을 다시 그린다.
- 채팅(claude.ai)은 파일이 없으니 지금처럼 메모리 `/topics/github.md`를 쓴다.

1. **깃허브 연결 확인 (C):**
   - Code 탭: 위 명령의 `ACCOUNT`. `NONE`이면 `gh auth login --web`으로 브라우저 로그인 창을 연다. 비밀번호·토큰·한 번만 쓰는 코드는 Claude가 입력하지 않고 사용자가 직접 넣는다.
   - 채팅: claude.ai 깃허브 연결이 없으면 연결 화면 링크와 "설정 → 커넥터 → GitHub 연결" 한 줄을 보여 주고, 연결되면 이어서 한다.
2. **git 스킬 설치:**
   - Code 탭: `skillbox-git` 플러그인에 git 스킬(SKILL.md, reference.md, ui/)이 들어 있다. 위 **자동 설치**가 사용자 설정에 플러그인을 켜 두면 다음 세션부터 모드와 스킬이 함께 올라온다. claude.ai 계정에 올린 git 스킬도 Code 세션에 동기화되지만, 패널(모드)은 플러그인으로만 깔린다.
   - 채팅: 이 스킬 카드를 저장한다.
3. **창 띄우기:**
   - **Code 탭 + 모드 있음(`MOD=yes`): 위젯을 그리지 않는다.** 탭 3개(팀원·폴더 / 사용할 스킬 / 저장)는 모드 패널이 이미 보여 준다. 바꿀 데이터가 있으면 `data.json`만 고쳐 쓴다(목표 5초).
   - **Code 탭 + 패널이 아직 없음(`MOD=no`·`pending`):** 그 세션에서는 빈손으로 두지 않는다. 채팅과 같은 **위젯**(아래 jsDelivr 세 줄, 메시지 안 창)을 띄우고, 위 자동 설치 한 줄을 붙인다.
   - **채팅(버튼 창 도구 있음):** 디자인 코드는 jsDelivr에서 불러오고, Claude는 아래 세 줄만 쓴다. `window.DATA`만 실제 값으로 채운다(6절). `var DATA`로 쓰면 채팅이 스크립트를 따로 실행해 목록이 비고 버튼이 안 눌린다. 메인 창은 `main.js`, 저장 창은 `thread-save.js`.
```html
<h2 class="sr-only">깃 창</h2><div id="sb-git"></div>
<script>window.DATA={...};</script>
<script src="https://cdn.jsdelivr.net/gh/adrew2880-collab/skillbox-adrew@v1.16.1/skills/git/ui/dist/main.js" onerror="document.getElementById('sb-git').innerHTML='<button onclick=&quot;sendPrompt(\'깃 창 전체 코드로 다시 띄워줘\')&quot;>창 다시 띄우기 ↗</button>'"></script>
```
     - jsDelivr가 막혀 "깃 창 전체 코드로 다시 띄워줘"가 오면 지금 방식으로 한다: 스킬 폴더 `ui/main.html`을 통째로 넣되, `<!-- 파일로 바로 열 때만 …-->`부터 그 뒤 첫 `</script>`까지는 빼고 `var DATA` 줄만 바꾼다.
     - `ui/dist/*.js`는 `ui/build.py`가 `ui/*.html`에서 만든다. HTML을 고치면 build.py를 돌리고 같이 커밋한다.
   - Code 탭 모드: 고정 패널 하나에 탭 3개(팀원·폴더 / 사용할 스킬 / 저장). 스레드를 만들지 않는다. 채팅 위젯(대체 화면): 메인 창에 탭 2개, 저장은 같은 대화에 저장 창.
   - 아직 설치 안 된 메인 스킬(`skillbox-adrew` 7개 중 git을 뺀 나머지)은 스위치 자리에 **다운로드 버튼**으로 보여 준다. 누르면 "설치 중…"이 되고 설치 요청이 온다. Claude는 `~/.claude/skills/<이름>/SKILL.md`(채팅은 스킬 카드 저장)로 설치를 **확인한 뒤에만** `installed`·`on`을 켠다(Code 탭은 `data.json`, 채팅은 창을 다시 띄움). 실패하면 installed는 그대로 두고 `failed[<이름>]="<무슨 오류> → <해결 방법>"`. 제거 버튼은 쓰레기통 아이콘이다.
4. **첫 안내: 이 4줄 + 오류 줄만.** 다른 사용법·명령 목록은 붙이지 않는다.
```
다른 프로젝트·채팅에서 창 띄우기: /git
창 닫기: "깃 창 닫기"
깃허브 연동 계정 변경: /git account change
깃허브 연동 재확인: /git account check
```
   - 오류가 있으면 그 아래에 오류마다 한 줄씩: `⚠️ <무슨 오류> → <해결 방법>`. 예: `⚠️ 이 대화에는 버튼 창 도구가 없어요 → Code 탭이나 웹 claude.ai에서 /git`
   - Code 탭 설치 관련 줄은 위 **자동 설치** 3·4번 문구만 쓴다.
5. 안내했다는 표시: Code 탭은 `config.json`의 `"guided": true`, 채팅은 메모리 `/topics/github.md`에 `명령어 안내함`. 다음부터는 물을 때만 다시 보여 준다.

### 0-1. 지원 범위와 대체 화면 (E)
- 1순위: Code 탭 모드 패널(프롬프트 위에 고정, 스크롤해도 같은 자리, 접기 가능). 탭 3개(팀원·폴더 / 사용할 스킬 / 저장).
- 2순위: 버튼 창 도구가 있는 채팅(웹 claude.ai 등): `ui/` 위젯 6절.
- 버튼 창 도구가 없는 채팅(데스크톱 앱 채팅 탭 프로젝트 대화): AskUserQuestion으로 선택 버튼을 띄운다. 그것도 없으면 글 메뉴로 답하고, 4번 아래 오류 한 줄로 이유를 알린다.

### 0-2. `/git account change|check`
- `change`: 1번 연결 확인을 다시 한다. 다른 계정으로 로그인하면 그 계정으로 연동하고 Code 탭은 `~/.skillbox/config.json`, 채팅은 `/topics/github.md`를 고친다.
- `check`: 계정 이름, 권한(읽기·쓰기), 접근 가능한 저장소 수를 **한 줄**로 답한다. 예: `🔐 adrew2880-collab · 쓰기 가능 · 저장소 12개`

## 1. 명령어 안내
### 기본 명령 7개 (`/git command`)
`/git`만 치면 명령 대신 창(6절)을 띄운다.
| 명령 | 하는 일 |
|---|---|
| `/git new <이름>` | 새 프로젝트 시작: 비공개 저장소를 만들고 이 채팅과 PC에 연결 |
| `/git status [이름\|all]` | 진행 상황 보기 |
| `/git update [이름]` | 최신으로 받아 오고 바뀐 내용 요약 |
| `/git commit [메시지]` | 지금 만든 것 커밋 |
| `/git commit-at <시간>` | 커밋 예약 (예: `오늘 23:00`, `매일 22:30`) |
| `/git push` | 깃허브에 올리기 |
| `/git push-at <시간>` | 푸시 예약 |

더 많은 기능은 `/git command detail`

### 전체 명령 (`/git command detail`, 또는 "깃 기능 더 알려줘")
| 명령 | 하는 일 |
|---|---|
| `/git use <스킬\|프리셋\|all>` | 이미 저장된 스킬을 이 대화·프로젝트에서 쓰기 (없으면 기본 저장소에서 설치) |
| `/git setup` | 내 계정 연동(1회)과 커밋 이름·이메일 설정 |
| `/git account change` / `/git account check` | 깃허브 연동 계정 바꾸기 / 연동·권한·저장소 수 한 줄 확인(0-2절) |
| `/git new <이름> [private\|public] [unity\|web\|python\|empty]` | 새 저장소(기본 비공개) + 프로젝트 뼈대 + 이 채팅·PC 연결 |
| `/git open <이름>` | 기존 저장소를 이 채팅과 PC 양쪽에 연결 |
| `/git list` | 내 프로젝트 목록 |
| `/git sync` | 커밋 → 받아오기 → 푸시 한 번에 |
| `/git schedule` | 예약 목록 / `/git schedule cancel <번호>` 취소 |
| `/git auto on\|off` | 자동 업로드 켜기·끄기 |
| `/git branch <이름>` / `/git pr [제목]` | 작업 브랜치 만들기 / PR 만들기 |
| `/git invite <아이디> [역할] [폴더]` | 팀원 초대 준비 (역할·폴더를 안 정하면 전체 관리자) |
| `/git join [owner/repo]` | 초대 수락 후 연결 (저장소를 안 적으면 가장 최근 초대) |
| `/git start <#번호>` | 할 일(이슈) #번호를 내가 맡아서 시작: 담당자를 나로 바꾸고 작업 브랜치 만들기 |
| `/git done` | 맡은 일 마무리: 커밋·푸시·PR·리뷰 요청 |
| `/git review <#PR>` | PR 요약과 위험한 곳, 리뷰 의견 초안 |
| `/git check` | 겹치는 수정·담당 밖 수정·오래된 브랜치 찾기 |
| `/git lock <파일>` / `/git unlock <파일>` | Unity 씬·프리팹 잠그기 |
| `/git team` / `/git standup [at <시간>]` | 팀 현황 / 매일 팀 요약 |
| `/git handoff [메모]` | 다음 사람에게 넘기는 메모 |
| `/git skill push` / `/git skill pull <저장소> [형식]` | 스킬 배포·불러오기(github-hub 3절) |

## 1-1. 스킬 켜기·끄기 응답 형식
스킬 패널의 적용 버튼으로 "이 프로젝트 스킬 설정 적용"이 들어오면, 답은 아래처럼 목록 두 줄과 문장 두 개로만 끝낸다.
```
ON: codex-duo, git, github-hub
OFF: dtn-walkframe-making
적용했어요. 다시 바꾸려면 스킬 패널에서 스위치를 바꾸고 적용을 누르면 돼요.
```
- 켠 것이 없으면 `ON: 없음`, 끈 것이 없으면 `OFF: 없음`으로 쓴다.
- 꺼진 스킬 때문에 작업 방식이 바뀌는 게 있으면, 두 번째 문장을 그 내용 한 줄로 바꾼다.

## 2. 프로젝트 기록부
- 메모리 `/topics/github.md`의 `## 프로젝트` 아래에 프로젝트 하나당 한 줄을 둔다: `이름 | owner/repo | 공개범위 | PC 경로 | 시작일`.
- 진행 상황 자체는 각 저장소의 `PROGRESS.md` 맨 위 3줄(현재/다음/막힌 것)에 둔다. 메모리에 진행 상황을 복사하지 않는다.

## 3·4. 명령별 동작과 팀 명령
`/git new·open·list·status·update·commit·push·sync·commit-at·push-at·auto`와 팀 명령(`invite·join·start·done·review·check·lock·unlock·standup·handoff`)의 자세한 절차는 **같은 폴더의 `reference.md`**에 있다. 그 명령을 실제로 실행할 때만 해당 절을 읽는다(`/git`으로 창만 띄울 때는 읽지 않는다).

## 5. 스킬 저장소 자동 업데이트
- 사용자의 스킬 저장소는 `adrew2880-collab/skillbox-adrew`이다(다른 사용자는 자기 저장소).
- 다른 계정에서 "깃허브 adrew2880-collab/skillbox-adrew 스킬 전부 불러와줘"라고 하면 `skills/`의 SKILL.md를 모두 읽고 propose_skills로 띄운다(한 번에 3개씩). 카드를 다 띄운 뒤 같은 답 안에서 0절대로 깃 창(메인 창)과 안내 4줄을 바로 보여 준다. git 스킬이 아직 저장되기 전이어도 저장소의 `skills/git/ui/`와 이 절을 읽어 그대로 한다.
- 이 저장소에 든 스킬을 고치면(propose_skills로 수정을 제안할 때) 같은 턴에 다음을 자동으로 한다.
  1. `skills/<name>/SKILL.md` 갱신
  2. `zips/` 다시 만들기
  3. `plugin.json` 버전 올리기
  4. 커밋, 푸시
- 사용자가 요청한 규칙이라 따로 묻지 않는다.
- 보고는 한 줄: "🔄 스킬 저장소도 업데이트했어요 (v1.4.0)".

## 6. 화면(UI) 띄우기
명령어를 몰라도 버튼으로 쓰게 하는 것이 기본이다. 창은 visualize 도구의 `show_widget`으로 띄우고, 버튼은 `sendPrompt`로 명령을 보내 온다.

**띄우는 순서 (빠르게, 실패해도 멈추지 않게):**
1. 먼저 한 줄로 "깃 창 여는 중이에요"라고 답을 시작한다. 사용자가 빈 화면만 보며 기다리지 않게 하기 위해서다.
2. visualize 도구가 있는지 확인한다(`show_widget`, 필요하면 ToolSearch로 불러옴). 처음 띄울 때는 `read_me`(modules: interactive, mockup)를 먼저 한 번 부른다.
3. 데이터는 가장 가까운 곳부터 쓴다: `~/.skillbox/cache/data.json`(Code 탭) → 이 세션의 skillbox 클론 → `gh`/`add_repo`. 디자인 코드는 jsDelivr(0절 3번).
4. **대체 화면:** visualize 도구가 없거나 템플릿을 못 가져오면, AskUserQuestion으로 같은 기능의 버튼(커밋, 푸시, 저장소 고르기, 스킬 켜기)을 띄우고 이유를 한 줄로 알린다. 그것도 없으면 7줄 이내 글 메뉴로 답한다.
5. `/git`이 짧은 시간에 두 번 들어오면(예: `/git`과 `/anthropic-skills:git`) 한 번만 처리한다.

**템플릿 위치:**
- 기본은 0절 3번의 jsDelivr 세 줄(`<div id="sb-git">` + `window.DATA` + `dist/main.js` 또는 `dist/thread-save.js`)이다. 템플릿을 통째로 쓰지 않으니 `ui/`가 없는 스킬 카드에서도 그대로 된다.
- jsDelivr가 막혔을 때만 이 스킬 폴더의 `ui/main.html`·`ui/thread-save.html`(없으면 깃허브 `skills/git/ui/`)을 통째로 쓴다. 파일 전용 블록은 빼고 `var DATA` 줄만 바꾼다(통째로 넣을 때는 한 스크립트 안이라 `var`여도 된다).
- `DATA` 말고는 고치지 않는다. 그래야 디자인이 매번 같다.

**메인 대화와 스레드 배치 (스레드는 만들지 않는다):**
| 상황 | 화면 |
|---|---|
| Code 탭 + 모드 있음, `/git` | 프롬프트 바로 위 **고정 패널**(메시지 흐름 밖, 대화를 스크롤해도 같은 자리)을 펼친다. 패널 안 탭 3개: 팀원·폴더 / 사용할 스킬 / 저장. 한 패널에서 전환 |
| Code 탭 + 모드 있음, "깃 창 닫기" 또는 `/git close` | 패널을 접는다(탭 줄 한 줄만 남음). `/git`이나 ▼ 펼치기로 다시 |
| 저장(커밋·푸시) | 패널의 **저장 탭**에서 끝낸다. 저장 창을 스레드로 따로 열지 않는다 |
| 패널 버튼(커밋·푸시·저장소 추가·이름/이메일·초대 수락·↻·받기) | 모드가 `git`·`gh`를 직접 실행하고 결과를 패널 아래 한 줄로: `✓ 푸시 완료 23:50` / `⚠️ 오류 → 해결`. Claude 턴이 필요 없다 |
| 모드 없는 채팅(claude.ai, 데스크톱 앱 채팅 탭 프로젝트 대화·스레드 창) | **대체 화면**: 위젯이 메시지 안에 뜬다(0절 3번 jsDelivr 세 줄). 메인 창 하나에 탭 2개 + 저장은 `thread-save.js`를 같은 대화에 한 번 더. 버튼은 `sendPrompt`로 명령을 보내고, 동작이 끝나면 같은 창을 새 상태로 한 번 더 띄운다 |
- 모드 패널은 Claude Code(Code 탭·터미널·VS Code)에서만 뜬다. 데스크톱 앱 **채팅** 탭의 프로젝트 대화와 오른쪽 스레드 창은 claude.ai 채팅이라 모드가 돌지 않는다.
- 저장 탭 내용: 커밋 버튼(누르면 메시지 칸, 비우면 "이 대화 진행 상황"), 푸시 버튼, 저장소 위치(계정/저장소 + 퍼블릭·프라이빗 스위치 + 저장소 추가), 커밋 이름·이메일(`git config`, 수정 가능), 마지막 커밋·푸시 시간.
- "깃 창 끄기"(채팅)라고 하면 이 대화에서는 위젯을 자동으로 띄우지 않고 글로만 답한다. `/git`을 치면 다시 띄운다.

**DATA 채우는 법 (메인 창):**
- `account`: 연동 계정(Code 탭 `~/.skillbox/config.json`, 채팅 `/topics/github.md`)
- `team`: 연결된 저장소의 `TEAM.md`를 직책별로 묶는다. 없으면 `[{t:'관리',c:'violet',m:[{n:계정,r:'관리자',p:'/ (전체)'}]}]`
- `repos`: `list_repos` 결과의 이름들
- `repo`, `files`: 지금 프로젝트 저장소와 그 파일 목록(`git ls-files`, 최대 300개)
- `info`: 스킬 이름 → 짧은 설명(6자 안팎)
- `folders`: `내 계정 스킬`(이 대화에서 보이는 사용자 스킬), 그다음 7절 기본 스킬 저장소마다 폴더 하나(`skillbox-adrew`, `ponytail`), 마지막으로 프로젝트 저장소 이름(그 저장소 `.claude/skills/`가 있으면)
- `presets`: 저장소 `presets/*.json`의 `{name: skills}`. `presetSrc`는 `skillbox-adrew/presets`
- `mine`, `on`: 이 프로젝트에서 쓰는 스킬과 켜짐 상태(CLAUDE.md의 스킬 설정, 없으면 켜진 프리셋)
- `invites`·`fetch`는 `/git refresh` 명령이 쓰는 `~/.skillbox/cache/team.json`에서 가져온다.
- `invites`: 받은 초대 `[{id, from, repo}]`. `gh api user/repository_invitations --jq '[.[]|{id:.id,from:.inviter.login,repo:.repository.full_name}]'`. 없으면 `[]`. 팀원·폴더 탭 맨 위에 `📨 <보낸사람>/<저장소> 초대` + [수락] [거절].
- `fetch`: 새로고침 결과 `{at:'HH:MM', n, by, when:'HH:MM', where, changed:[경로], err}`. `git fetch` 후 `git log HEAD..@{u} --format='%an%x09%at'`(n·by·when), `git diff --name-only HEAD...@{u}`(changed, where=가장 많이 바뀐 맨 위 폴더). 바뀐 폴더·파일에는 점이 붙는다.

**DATA 채우는 법 (저장 창):** `skill`(`skillbox git`), `project`, `account`, `repos`(`{n,v:'public'|'private',d:'마지막 푸시'}`), `sel`(퍼블릭·프라이빗 각각 기본으로 고를 저장소)

**버튼이 보내는 명령과 처리:**
- `/git commit|push --repo 계정/저장소 (이 대화 진행 상황)`: 이 대화에서 한 일을 `threads/<날짜>-<주제>.md`(한 일, 바뀐 파일, 다음 할 일)로 정리해 그 저장소에 커밋하고, push면 올린다. 대화 중 만든 파일이 있으면 함께 넣는다.
- `/git preset save "이름": 스킬들` / `/git preset delete "이름"`: `presets/<이름-영문화>.json`을 쓰거나 지우고 커밋·푸시한다.
- `이 프로젝트 스킬 설정 적용 — 켜기: … / 끄기: …`: 1-1절 형식으로 답하고, 연결된 프로젝트가 있으면 그 저장소 `CLAUDE.md`에 기록한다.
- `깃허브 계정/저장소의 경로 폴더 가져와줘|파일 받아줘`: 작업 폴더로 가져오고 파일 카드로 보내며, PC가 연결돼 있으면 기본 받기 위치에도 둔다.
- `폴더 탭에 계정/저장소 저장소 파일 목록 보여줘`: 그 저장소로 `repo`, `files`를 바꿔 메인 창을 다시 띄운다.
- `/git invite accept <id>` / `/git invite decline <id>`: `gh api -X PATCH|DELETE user/repository_invitations/<id>`. 수락하면 `team`에 `{t:'들어간 팀', m:[{n:보낸사람, r:'초대한 사람', p:저장소}]}`를 더하고 `repos`에 그 저장소를 넣어 창을 다시 띄운다(Code 탭은 data.json). 실패하면 `⚠️ <저장소> 초대 수락 실패 → 깃허브 알림에서 직접`.
- `/git refresh`: 아래 Bash 명령 **한 번**(jq 없이 git·`gh --jq`·awk만 씀, 약 2초)으로 `~/.skillbox/cache/team.json`에 `{fetch, invites}`를 쓰고, 그 값을 `DATA.fetch`·`DATA.invites`에 넣어 창을 다시 띄운다(Code 탭은 이 파일로 끝). 다른 도구로 JSON을 만들지 않는다.
```bash
B=~/.skillbox; mkdir -p $B/cache; T=$(date +%H:%M); E=""; git fetch --quiet 2>/dev/null || E="⚠️ 새로고침 실패 → 이 폴더가 깃 저장소인지, 원격이 있는지 확인"; L=$(git log 'HEAD..@{u}' --format='%an%x09%at' 2>/dev/null) || { [ -z "$E" ] && E="⚠️ 따라가는 원격 브랜치가 없어요 → git push -u origin <브랜치>"; }; C=$(git diff --name-only 'HEAD...@{u}' 2>/dev/null); I=$(gh api user/repository_invitations --jq '[.[]|{id:.id,from:.inviter.login,repo:.repository.full_name}]' 2>/dev/null || echo '[]'); { printf '%s\n' "$L" | sed 's/^/L\t/'; printf '%s\n' "$C" | sed 's/^/C\t/'; } | awk -F'\t' -v at="$T" -v err="$E" -v inv="$I" 'function q(s){gsub("\"","\\\"",s);return "\"" s "\""} $1=="L"&&$2!=""{n++; if(n==1){by=$2; w=strftime("%H:%M",$3)}} $1=="C"&&$2!=""{f=$2; ch=ch (ch?",":"") q(f); top=(index(f,"/")?substr(f,1,index(f,"/")-1):"/"); c[top]++; if(c[top]>best){best=c[top];wh=top}} END{printf "{\"fetch\":{\"at\":%s,\"n\":%d,\"by\":%s,\"when\":%s,\"where\":%s,\"changed\":[%s],\"err\":%s},\"invites\":%s}\n", q(at), n, q(by), q(w), q(wh), ch, q(err), inv}' > $B/cache/team.json; cat $B/cache/team.json
```
- `/git pull`: `git pull --ff-only` 후 `/git refresh`와 같이 다시 띄운다. 겹치면 `err`에 `⚠️ 받기 실패(내 변경과 겹침) → "깃 받기 도와줘"`.
- `/git invite <아이디>`: 깃허브 아이디만 받는다. `@`가 들어 있으면(이메일) 실행하지 않고 `⚠️ 개인 저장소는 깃허브 아이디로만 초대돼요 → 친구 깃허브 아이디를 넣어주세요` 한 줄. 아이디면 reference.md의 invite 절차.
- Code 탭 모드는 초대 수락·거절, 새로고침(↻), 받기를 `gh`·`git`으로 직접 해서 이 명령들이 오지 않는다. 초대 보내기만 `/git invite <아이디>`로 온다.

## 7. 스킬 불러오기 (`/git use`)와 기본 스킬
**기본 스킬 저장소:** `skillbox-adrew` 저장소 루트의 `sources.json`에 적힌 순서대로 쓴다. 지금은 둘이다.
- `adrew2880-collab/skillbox-adrew`: codex-duo, codex-duo-code, codex-duo-art, git, github-hub, codex-gpt-game-team, dtn-walkframe-making
- `DietrichGebert/ponytail` (MIT): ponytail, ponytail-review, ponytail-audit, ponytail-debt, ponytail-gain, ponytail-help
  - 포니테일은 원저작자 저장소에서만 받는다. 이름이 같은 다른 사본은 쓰지 않는다.
- 사용자가 저장소를 더 추가하라고 하면 `sources.json`에 넣고 커밋·푸시한다.

**`/git use <이름>`:** 한 번 저장한 스킬을 다른 프로젝트나 새 채팅에서 바로 쓰게 한다.
1. 이름이 프리셋이면 그 프리셋의 스킬 전부, `all`이면 기본 저장소의 스킬 전부를 대상으로 한다.
2. 대상 스킬이 이 계정에 이미 있으면(이 대화의 스킬 목록에 보이면) 설치하지 않는다. 이 대화에서 켜고, 연결된 프로젝트가 있으면 그 저장소 `CLAUDE.md`의 스킬 설정에 추가한다.
3. 없으면 기본 스킬 저장소에서 찾아 SKILL.md를 끝까지 읽은 뒤 설치한다.
   - claude.ai: propose_skills 카드
   - Claude Code: `~/.claude/skills/`에 복사. 포니테일은 사용자에게 `/plugin marketplace add DietrichGebert/ponytail`을 안내한다.
4. 답은 1-1절과 같은 모양으로 짧게 한다:
```
ON: ponytail, git
설치: ponytail (카드 저장 필요)
이 대화에서 바로 쓸게요.
```
5. 이름이 기억나지 않으면 `/git use`만 쳐도 된다. 그러면 사용할 스킬 창의 추가 목록을 연 채로 메인 창을 띄운다.

