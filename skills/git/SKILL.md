---
name: git
description: "/git" 명령어 모음. "/git command"로 목록을 보고, /git new·open·list·status·update·commit·commit-at·push·push-at·sync·auto·skill 등으로 깃허브 프로젝트를 만들고 연결하고 커밋·푸시(예약 포함)한다. 자세한 규칙은 github-hub 스킬을 따른다.
---

# /git 명령어

사용자가 `/git <명령> [인자]`라고 치면 아래 표대로 실행한다. 세부 규칙(안전, 연동, 팀, 스킬 배포)은 `github-hub` 스킬을 따른다.
- **명령 이름:** 한국어로 말해도 같은 명령으로 받는다. 예: "깃 상태 보여줘" → `/git status`.
- **보고:** 3줄 이내로, 쉬운 말로 한다.

## 0. 처음 쓸 때 (한 문장 불러오기, BRIEF v2 A~E)
사용자가 **"Skillbox_adrew의 git스킬 불러와줘"** 한 문장만 보내도 아래를 끝까지 자동으로 한다. 계정이 어디든 같다.

1. **깃허브 연결 확인 (C):**
   - Code 탭: `gh auth status`로 본다. 안 돼 있으면 `gh auth login --web`으로 브라우저 로그인 창을 연다. 비밀번호·토큰·한 번만 쓰는 코드는 Claude가 입력하지 않고 사용자가 직접 넣는다. 끝나면 그 계정으로 이어서 한다.
   - 채팅: claude.ai 깃허브 연결이 없으면 연결 화면 링크와 "설정 → 커넥터 → GitHub 연결" 한 줄을 보여 주고, 연결되면 이어서 한다.
   - 연동한 계정은 메모리 `/topics/github.md`와 `~/.skillbox/account`(Code 탭)에 적는다. 이미 있으면 확인만 하고 넘긴다.
2. **git 스킬 설치:**
   - Code 탭: `/plugin marketplace add adrew2880-collab/skillbox-adrew` 후 플러그인으로 설치하거나, skillbox git 모드를 연다.
   - 채팅: 이 스킬 카드를 저장한다.
   - 이미 설치돼 있으면 건너뛴다.
3. **창 띄우기:**
   - 메인 프로젝트 대화: **탭 2개**(팀원·폴더 / 사용할 스킬)를 6절 창으로 띄운다.
   - 스레드를 열 때마다 **저장 탭 1개**(커밋·푸시)가 같이 보인다. 저장 창은 작업 스레드에서만 띄운다.
   - 아직 설치 안 된 메인 스킬(`skillbox-adrew` 7개 중 git을 뺀 나머지)은 스위치 자리에 **다운로드 버튼**으로 보여 준다. 누르면 그 자리가 "설치 중…"으로 바뀌고 `/git use <이름>`이 온다. Claude는 `~/.claude/skills/<이름>/SKILL.md`(채팅은 스킬 카드 저장)로 설치를 **확인한 뒤에만** `DATA.installed[<이름>]=true`, `DATA.on[<이름>]=true`로 창을 다시 띄운다. 실패하면 installed는 그대로 두고 `DATA.failed[<이름>]="<무슨 오류> → <해결 방법>"`을 넣어 다시 띄운다(다운로드 버튼 옆 ⚠️ 한 줄). 제거 버튼은 쓰레기통 아이콘이다.
4. **메인 대화 안내 4줄 (D).** 이 4줄만, 그대로 보여 준다:
```
다른 프로젝트·채팅에서 창 띄우기: /git
창 닫기: "깃 창 닫기"
깃허브 연동 계정 변경: /git account change
깃허브 연동 재확인: /git account check
```
   - 오류가 있으면 그 아래에 오류마다 한 줄씩: `⚠️ <무슨 오류> → <해결 방법>`
   - 예: `⚠️ 이 대화에는 버튼 창 도구가 없어요 → Code 탭이나 웹 claude.ai에서 /git`
5. 메모리 `/topics/github.md`에 `명령어 안내함`을 적는다. 다음부터는 물을 때만 다시 보여 준다.

### 0-1. 지원 범위와 대체 화면 (E)
- 1순위: Code 탭 모드 패널(대화 옆에 고정). 탭 3개(팀원·폴더 / 사용할 스킬 / 저장).
- 2순위: 버튼 창 도구가 있는 채팅(웹 claude.ai 등): `ui/` 위젯 6절.
- 버튼 창 도구가 없는 채팅(데스크톱 앱 채팅 탭 프로젝트 대화): AskUserQuestion으로 선택 버튼을 띄운다. 그것도 없으면 글 메뉴로 답하고, 4번 아래 오류 한 줄로 이유를 알린다.

### 0-2. `/git account change|check`
- `change`: 1번 연결 확인을 다시 한다. 다른 계정으로 로그인하면 그 계정으로 연동하고 `/topics/github.md`와 `~/.skillbox/account`를 고친다.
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

## 3. 명령별 동작

### `/git new <이름> [private|public] [템플릿]`
1. **저장소 만들기:** 공개 범위의 기본은 private이다.
   - **PC에 gh가 있으면:** `gh repo create <owner>/<이름> --private --clone` (작업 폴더 `D:\GameProjects\<이름>` 등)
   - **없으면:** 미리 채운 링크를 준다: `https://github.com/new?name=<이름>&visibility=private`. 사용자가 Create를 누르면 다음으로 간다. 채팅 연결로는 새 저장소를 만들 수 없다.
2. **연결:** `add_repo(owner, 이름, push)`로 이 채팅에 붙인다.
3. **뼈대(템플릿별):**
   - unity: Unity용 `.gitignore`, `.gitattributes`(LFS: psd, wav, fbx)
   - web: `package.json`
   - python: `pyproject.toml`
   - 공통: README, `PROGRESS.md`(현재/다음/막힌 것), `AGENTS.md`, `tools/cc.ps1`(codex-duo-code 2~4절)
   - 사용자가 프로젝트 내용을 말했으면 README 첫 줄과 PROGRESS.md의 "다음"에 반영한다. 말하지 않았으면 이름만 넣고 진행한다.
4. **첫 커밋·푸시:** 사용자가 `/git new`를 친 것이 허락이므로 바로 한다.
5. **PC 연결:**
   - PC가 연결돼 있으면 장치 셸로 `git clone`을 한다.
   - 아니면 PC에서 칠 명령 한 줄을 준다.
6. **기록:** 프로젝트 기록부(2절)에 추가한다.
7. **보고:**
```
🆕 dungeon-guardian (비공개) 시작
- 연결: 이 채팅 ✅ · PC D:\GameProjects\dungeon-guardian ✅
- 다음: PROGRESS.md "다음" → 기획서 올리기
```

### `/git open <이름>`
- `add_repo`로 이 채팅에 붙이고 `git clone --depth 1`을 한다.
- PC 쪽은 폴더가 있으면 `git pull`, 없으면 `git clone`을 한다.
- 두 쪽 모두 같은 원격을 바라보게 해서, 클라우드에서 고친 것과 PC에서 고친 것이 깃으로 이어지게 한다.
- 연결 뒤 바로 `/git update`를 한다.

### `/git list` / `/git status`
- `list`: `list_repos`와 기록부를 합쳐 이름 · 공개범위 · 마지막 푸시 · PROGRESS "현재"를 한 줄씩 보여 준다.
- `status`: 프로젝트마다 다음 3줄로 보여 준다.
```
📍 dungeon-guardian: 현재 C04 적 AI · 다음 C05 보스 · 막힘 없음
   변경 3개(커밋 안 됨) · 원격보다 1커밋 앞 · 열린 이슈 2
```

### `/git update`
github-hub 1-3절(다시 불러오기)을 그대로 따른다. 받아 온 뒤 PROGRESS.md를 사용자와 맞춰 갱신하고 커밋한다.

### `/git commit` / `/git push` / `/git sync`
- **commit:**
  1. 비밀 파일 검사(github-hub 1-2절)
  2. `git add -A`
  3. 메시지 작성: 없으면 `git diff --stat`을 보고 한 줄로 쓴다
  4. 커밋
- **push:** `git pull --rebase` 다음 `git push`. 충돌이 나면 멈추고 파일 목록만 알린다.
- **sync:** commit → pull --rebase → push 순서로 한다.
- 사용자가 명령을 친 것 자체가 허락이므로 다시 묻지 않는다.

### `/git commit-at` / `/git push-at` (예약)
- **예약 도구:** 예약 작업 도구로 만든다. 사용자에게는 "예약 작업"이라고 부른다.
  - **PC 프로젝트:** `create_trigger`로 만들고 `requires_local_device=true`를 켠다. 실행 프롬프트에는 경로, 명령, 메시지, 멈출 조건을 모두 적는다.
  - **이 채팅 안에서 곧 할 일:** `send_later`로 이 세션에 알림을 걸어 두고 그때 실행한다.
- **시간 해석:** "오늘 23:00", "30분 뒤", "매일 22:30"을 Asia/Seoul 기준으로 해석한다. 반복 예약은 cron으로 만든다.
- **예약 실행의 규칙:**
  - 예약을 걸 때 사용자가 정한 것(커밋 또는 푸시, 그 저장소, 그 브랜치)만 한다. 그 밖의 일은 하지 않는다.
  - 변경이 없으면 아무것도 하지 않고 "변경 없음"으로 끝낸다.
  - 충돌, 비밀 파일, 빌드 실패 표시가 있으면 푸시하지 않고 보고만 한다.
- **확인:** 만든 뒤 한 줄로 알린다: "⏰ 23:00 dungeon-guardian 커밋+푸시 예약 (예약 작업 #2)". `/git schedule`로 목록을 보고, `cancel`로 취소한다.

### `/git auto on|off`
github-hub 1-2절. 켜면 리뷰를 통과한 커밋마다 자동으로 푸시한다. 세션마다 첫 푸시 때만 한 줄로 알린다.

## 4. 팀 명령 (비공개 저장소 공동 작업)
**원칙:** 같은 파일을 둘이 동시에 고치지 않게, 진행 기록도 사람별로 나눈다.
- `PROGRESS.md`는 전체 요약만 둔다(팀장 담당).
- 각자 진행은 `team/<아이디>.md`(현재/다음/막힘 3줄 + 넘김 메모)에 쓴다. 한 파일을 여럿이 고쳐서 생기는 충돌을 없앤다.

### `/git invite <아이디> [역할] [폴더]` (팀장)
1. 초대는 깃허브 정책상 사용자가 직접 한다. 링크를 준다: `https://github.com/<owner>/<repo>/settings/access` → Add people → 아이디.
   - **역할·폴더를 안 정하면 전체 관리자로 둔다.** TEAM.md 역할은 `관리자(전체)`, 맡은 폴더는 `전체`로 쓰고, CODEOWNERS에 `* @<아이디>`를 추가한다.
   - 개인 계정 저장소는 깃허브 권한이 주인과 협업자 두 가지뿐이다. 협업자도 코드 읽기·쓰기·브랜치·PR은 다 된다. 설정 변경 같은 진짜 관리자 권한까지 주려면 조직(Organization) 저장소로 옮겨야 한다는 것만 한 줄로 알린다.
2. Claude는 `TEAM.md`에 한 줄을 추가하고, `.github/CODEOWNERS`에 `<폴더> @<아이디>`를 추가하고, `team/<아이디>.md`를 만든다. 그다음 커밋·푸시한다.
3. 팀원에게 보낼 안내문을 만든다(복사용): 저장소 주소, 역할, 맡은 폴더, `/git join <owner/repo>` 한 줄.

### `/git join [owner/repo]` (팀원)
1. **초대 수락:** `/git join`이라고 치면 그 자체가 수락 요청이다.
   - **저장소를 안 적었을 때:**
     - PC에 gh가 있으면 `gh api user/repository_invitations`로 대기 중인 초대를 보고, 가장 최근 것(`created_at` 최신) 하나만 `gh api -X PATCH user/repository_invitations/<id>`로 수락한다. 다른 초대는 건드리지 않는다.
     - gh가 없으면 https://github.com/notifications 를 안내해 맨 위 초대를 누르게 한다.
   - **저장소를 적었을 때:** 그 저장소 초대만 수락한다. gh가 없으면 `https://github.com/<owner>/<repo>/invitations` 링크를 준다.
   - 대기 중인 초대가 없으면 "받은 초대가 없어요"라고 하고 멈춘다.
2. **연결:** 처음이면 github-hub 0절(내 계정 연동)을 한다.
3. **받기:** `add_repo`로 이 채팅에 붙이고, PC에도 클론한다(`/git open`과 같음).
4. **역할 확인:** `TEAM.md`에서 내 역할과 폴더를 읽어 3줄로 알려 준다.
5. **작업 환경:** AGENTS.md와 `tools/cc.ps1`이 있으면 codex-duo 모드도 이 프로젝트에 켠다.
6. **기록:** 메모리 기록부에 프로젝트를 추가한다.

### `/git start <#번호>` (할 일 맡기)
이슈는 깃허브에 올린 "할 일" 카드다. `/git start #12`는 "할 일 12번을 내가 맡아서 지금 시작할게"라는 뜻이다.
`gh issue edit <번호> --add-assignee @me`(또는 깃허브 연결로 같은 작업) → 브랜치 `<아이디>/<번호>-<짧은설명>` 생성 → `team/<아이디>.md`의 "현재"를 갱신 → 보드가 있으면 "진행 중"으로 옮긴다.

### `/git done`
1. 커밋 → `git pull --rebase origin main` → 푸시
2. PR 생성: 제목은 할 일(이슈) 제목, 본문은 템플릿 + `Closes #번호`, 리뷰어는 CODEOWNERS가 자동 지정
3. `team/<아이디>.md` 갱신
4. 잠근 파일이 있으면 풀지 물어본다

### `/git review <#PR>`
- 바뀐 파일 목록을 보고, 큰 PR은 codex-duo-code REVIEW 세트(읽기 전용)로 맡긴다.
- 사용자에게 보여 주는 것:
  - 요약 3줄
  - 위험한 곳(파일:줄)
  - 리뷰 의견 초안
- 의견은 사용자가 확인한 뒤 올린다.

### `/git check`
- 열린 PR들과 내 브랜치에서 같은 파일을 고치는 곳을 찾는다.
- 담당(CODEOWNERS) 밖 폴더를 고친 커밋을 찾는다.
- 7일 넘게 멈춘 브랜치를 찾는다.
- 문제가 없으면 "깨끗해요" 한 줄로 끝낸다.

### `/git lock <파일>` / `/git unlock <파일>`
- Unity 씬(.unity)·프리팹(.prefab)은 병합이 어렵다. 그래서 Git LFS 잠금(`git lfs lock <파일>`)을 쓴다.
- 미리 `.gitattributes`에 `*.unity lockable`, `*.prefab lockable`을 둔다(`/git new unity`가 만든다).
- 잠금 목록은 `git lfs locks`로 보고, 남이 잠근 파일을 고치려 하면 먼저 알린다.
- LFS 잠금은 PC의 git에서 동작한다. 클라우드 채팅에서는 목록만 확인한다.

### `/git standup [at <시간>]`
- 지난 24시간의 커밋, PR, 이슈와 각자의 `team/*.md`를 모아 사람별로 한 줄씩 보여 준다.
```
👥 민수: 어제 인벤토리 UI PR · 오늘 아이템 툴팁 · 막힘 없음
   지은: 어제 보스 그림 v2 · 오늘 공격 애니 · ⚠️ 팔레트 결정 필요
```
- `at 09:00`을 붙이면 매일 그 시간에 도는 예약 작업으로 만든다. 결과는 알림으로 받는다.

### `/git handoff [메모]`
`team/<아이디>.md`의 "넘김" 칸에 메모, 멈춘 지점(파일·함수), 다음에 할 일을 적고 커밋·푸시한다. 다음 사람은 `/git update`를 하면 볼 수 있다.

### 비공개 저장소 권한 메모
- 팀원은 저장소 협업자(Collaborator)여야 한다.
- 팀원 쪽 Claude가 저장소를 못 붙이면(add_repo 오류), 팀원에게 자기 계정의 Claude 깃허브 연결을 확인하게 한다.
- 그래도 안 되면 저장소 주인 쪽 Claude 앱 접근 범위에 그 저장소가 들어 있는지 확인한다.

## 5. 스킬 저장소 자동 업데이트
- 사용자의 스킬 저장소는 `adrew2880-collab/skillbox-adrew`이다(다른 사용자는 자기 저장소).
- 다른 계정에서 "깃허브 adrew2880-collab/skillbox-adrew 스킬 전부 불러와줘"라고 하면 `skills/`의 SKILL.md를 모두 읽고 propose_skills로 띄운다(한 번에 3개씩). 카드를 다 띄운 뒤 같은 답 안에서 0절대로 깃 창(메인 창)과 3줄 사용법·5줄 명령 안내를 바로 보여 준다. git 스킬이 아직 저장되기 전이어도 저장소의 `skills/git/ui/`와 이 절을 읽어 그대로 한다.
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
3. 템플릿과 데이터는 가장 가까운 곳부터 쓴다. 스킬 폴더의 `ui/` → 이 세션에 이미 있는 skillbox 클론 → `add_repo` 후 `git clone --depth 1`. 클론이 2분 넘게 걸리거나 실패하면 기다리지 말고 4로 간다.
4. **대체 화면:** visualize 도구가 없거나 템플릿을 못 가져오면, AskUserQuestion으로 같은 기능의 버튼(커밋, 푸시, 저장소 고르기, 스킬 켜기)을 띄우고 이유를 한 줄로 알린다. 그것도 없으면 7줄 이내 글 메뉴로 답한다.
5. `/git`이 짧은 시간에 두 번 들어오면(예: `/git`과 `/anthropic-skills:git`) 한 번만 처리한다.

**템플릿 위치:**
- 이 스킬 폴더의 `ui/main.html`(메인 창), `ui/thread-save.html`(저장 창)을 쓴다.
- 스킬 폴더에 `ui/`가 없으면(claude.ai 카드로 저장한 경우) 깃허브 `adrew2880-collab/skillbox-adrew`의 `skills/git/ui/`를 읽어서 쓴다(`add_repo` 읽기 + clone).
- 템플릿 맨 아래 스크립트의 `var DATA={...}` 한 줄만 실제 값으로 바꾸고, 나머지 HTML·CSS는 고치지 않는다. 그래야 디자인이 매번 같다.

**언제 어떤 창을 띄우나:**
| 상황 | 창 |
|---|---|
| `/git`, "깃 열어줘", 대화 첫 깃 요청이고 아직 작업 결과가 없음 | 메인 창 |
| 작업 스레드에서 `/git` 또는 "저장해줘", 이 대화에서 파일을 만들거나 고친 뒤 | 저장 창 |
| 스킬 설치 직후 첫 안내 | 둘 다 |
| 커밋·푸시·프리셋 저장 같은 버튼 동작이 끝난 뒤 | 같은 창을 새 상태로 한 번 더 |
- 창은 채팅 안에 뜨기 때문에 화면 특정 위치에 고정할 수 없다. 메인 창은 탭 2개(팀원·폴더 / 사용할 스킬)로 나누고, 사용할 스킬 탭 안에서 왼쪽 프리셋 목록·오른쪽 스킬 줄로 놓는다. 저장 탭은 스레드에서 따로 붙는다.
- "깃 창 끄기"라고 하면 이 대화에서는 창을 자동으로 띄우지 않고 글로만 답한다. `/git`을 치면 다시 띄운다.

**DATA 채우는 법 (메인 창):**
- `account`: 연동 계정(`/topics/github.md`)
- `team`: 연결된 저장소의 `TEAM.md`를 직책별로 묶는다. 없으면 `[{t:'관리',c:'violet',m:[{n:계정,r:'관리자',p:'/ (전체)'}]}]`
- `repos`: `list_repos` 결과의 이름들
- `repo`, `files`: 지금 프로젝트 저장소와 그 파일 목록(`git ls-files`, 최대 300개)
- `info`: 스킬 이름 → 짧은 설명(6자 안팎)
- `folders`: `내 계정 스킬`(이 대화에서 보이는 사용자 스킬), 그다음 7절 기본 스킬 저장소마다 폴더 하나(`skillbox-adrew`, `ponytail`), 마지막으로 프로젝트 저장소 이름(그 저장소 `.claude/skills/`가 있으면)
- `presets`: 저장소 `presets/*.json`의 `{name: skills}`. `presetSrc`는 `skillbox-adrew/presets`
- `mine`, `on`: 이 프로젝트에서 쓰는 스킬과 켜짐 상태(CLAUDE.md의 스킬 설정, 없으면 켜진 프리셋)

**DATA 채우는 법 (저장 창):** `skill`(`skillbox git`), `project`, `account`, `repos`(`{n,v:'public'|'private',d:'마지막 푸시'}`), `sel`(퍼블릭·프라이빗 각각 기본으로 고를 저장소)

**버튼이 보내는 명령과 처리:**
- `/git commit|push --repo 계정/저장소 (이 대화 진행 상황)`: 이 대화에서 한 일을 `threads/<날짜>-<주제>.md`(한 일, 바뀐 파일, 다음 할 일)로 정리해 그 저장소에 커밋하고, push면 올린다. 대화 중 만든 파일이 있으면 함께 넣는다.
- `/git preset save "이름": 스킬들` / `/git preset delete "이름"`: `presets/<이름-영문화>.json`을 쓰거나 지우고 커밋·푸시한다.
- `이 프로젝트 스킬 설정 적용 — 켜기: … / 끄기: …`: 1-1절 형식으로 답하고, 연결된 프로젝트가 있으면 그 저장소 `CLAUDE.md`에 기록한다.
- `깃허브 계정/저장소의 경로 폴더 가져와줘|파일 받아줘`: 작업 폴더로 가져오고 파일 카드로 보내며, PC가 연결돼 있으면 기본 받기 위치에도 둔다.
- `폴더 탭에 계정/저장소 저장소 파일 목록 보여줘`: 그 저장소로 `repo`, `files`를 바꿔 메인 창을 다시 띄운다.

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

