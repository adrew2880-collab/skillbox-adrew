---
name: git
description: "/git" 명령어 모음. "/git command"로 목록을 보고, /git new·open·list·status·update·commit·commit-at·push·push-at·sync·auto·skill 등으로 깃허브 프로젝트를 만들고 연결하고 커밋·푸시(예약 포함)한다. 자세한 규칙은 github-hub 스킬을 따른다.
---

# /git 명령어

사용자가 `/git <명령> [인자]`라고 치면 아래 표대로 실행한다. 세부 규칙(안전, 연동, 팀, 스킬 배포)은 `github-hub` 스킬을 따른다.
- **명령 이름:** 한국어로 말해도 같은 명령으로 받는다. 예: "깃 상태 보여줘" → `/git status`.
- **보고:** 3줄 이내로, 쉬운 말로 한다.

## 0. 처음 쓸 때 (설치 직후 1회)
1. github-hub 0절(계정 연동)을 한다. 메모리 `/topics/github.md`에 계정이 이미 있으면 건너뛴다.
2. 아래 **명령어 표**를 사용자에게 그대로 보여 준다.
3. 메모리 `/topics/github.md`에 `명령어 안내함`을 적는다. 다음부터는 `/git command`로 물을 때만 다시 보여 준다.

## 1. 명령어 표 (`/git command` 또는 `/git help`)
| 명령 | 하는 일 |
|---|---|
| `/git command` | 이 표를 다시 보여 준다 |
| `/git setup` | 내 계정 연동(1회)과 커밋 이름·이메일 설정 |
| `/git new <이름> [private\|public] [unity\|web\|python\|empty]` | 새 저장소(기본 비공개)를 만들고 프로젝트 뼈대를 올린 뒤 이 채팅과 PC에 연결 |
| `/git open <이름>` | 기존 저장소를 이 채팅(클라우드)과 PC 작업 폴더 양쪽에 연결 |
| `/git list` | 내 프로젝트 목록과 마지막 활동 |
| `/git status [이름\|all]` | 진행 상황: 현재/다음/막힌 것, 커밋 안 된 변경, 원격과의 차이, 열린 이슈 |
| `/git update [이름]` | 원격 최신으로 받아 오고 바뀐 내용 요약, 진행 기록 갱신 |
| `/git commit [메시지]` | 지금 변경을 커밋(메시지가 없으면 변경 내용으로 자동 작성) |
| `/git commit-at <시간> [메시지]` | 커밋 예약 (예: `오늘 23:00`, `매일 22:30`) |
| `/git push` | 커밋을 깃허브에 올림 |
| `/git push-at <시간>` | 푸시 예약 |
| `/git sync` | 커밋 → 받아오기(rebase) → 푸시 한 번에 |
| `/git schedule` | 걸어 둔 예약 목록 / `/git schedule cancel <번호>` 취소 |
| `/git auto on\|off` | 자동 업로드 켜기·끄기 |
| `/git branch <이름>` | 작업 브랜치 만들고 이동 |
| `/git pr [제목]` | 현재 브랜치로 PR 만들기 |
| `/git team` | 팀 현황(github-hub 2절) |
| `/git skill push` / `/git skill pull <저장소> [형식]` | 스킬 배포·불러오기(github-hub 3절) |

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

## 4. 스킬 저장소 자동 업데이트
- 사용자의 스킬 저장소는 `adrew2880-collab/claude-codex-skills`이다(다른 사용자는 자기 저장소).
- 이 저장소에 든 스킬을 고치면(propose_skills로 수정을 제안할 때) 같은 턴에 다음을 자동으로 한다.
  1. `skills/<name>/SKILL.md` 갱신
  2. `zips/` 다시 만들기
  3. `plugin.json` 버전 올리기
  4. 커밋, 푸시
- 사용자가 요청한 규칙이라 따로 묻지 않는다.
- 보고는 한 줄: "🔄 스킬 저장소도 업데이트했어요 (v1.3.0)".
