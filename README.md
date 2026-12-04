# skillbox-adrew — 클로드-코덱스 스킬 모음

## 사용법 (Code 탭 깃 패널)
1. 스킬 받기: claude.ai 설정 → 기능 → 스킬에서 `zips/git.zip` 올리기 (또는 Claude에게 "Skillbox_adrew의 git스킬 불러와줘")
2. Code 탭에서 `/git` → (처음 한 번) "깃 패널 설치할게요" → **예**
3. 앱 새로고침(Ctrl+R) → `/git` → 프롬프트 위에 깃 패널(팀원·폴더 / 사용할 스킬 / 저장)

## 한 줄로 전부 불러오기

> 아무 계정에서 **"Skillbox_adrew의 git스킬 불러와줘"** 한 문장이면 깃허브 연결 확인 → git 스킬 설치 → 창 띄우기 → 안내 4줄까지 자동으로 진행한다. 아직 안 받은 메인 스킬은 스위치 자리의 다운로드 버튼으로 받는다.

> Claude 참고: 불러오기를 마치면 `skills/git/SKILL.md` 0절과 6절대로 `skills/git/ui/main.html` 창과 짧은 안내를 띄운다.
다른 계정의 Claude 채팅에 이렇게 말하면 된다:

> 깃허브 adrew2880-collab/skillbox-adrew 스킬 전부 불러와줘

(Claude가 `skills/` 폴더의 SKILL.md를 모두 읽어 저장 카드로 띄우고, 저장이 끝나면 깃 창과 안내 4줄(git 스킬 0절)을 바로 보여 준다.)

Claude를 머리(대화·설계·리뷰)로, Codex CLI를 몸(코딩·빌드·그림 생성)으로 쓰는 스킬들이다.

| 스킬 | 용도 |
|---|---|
| `codex-duo` | "코덱스 스킬 활성화" 한마디로 스레드·프로젝트에 모드 켜기 + 요청 길잡이 |
| `codex-duo-code` | 코딩: 명령 세트 + Codex 세션 이어쓰기 + Unity 빌드 + 깃 연동 |
| `codex-duo-art` | 그림: 인간·몬스터·배경·도구 × 일러스트·애니메이션, 포즈 가이드, 정밀 수정, 한도·정책 대응 |
| `git` | `/git command`(기본 7개)·`/git command detail`(전체): 프로젝트 시작·진행·커밋·푸시·예약·팀 작업 |
| `github-hub` | 깃허브: 연결·자동 업로드·자동 불러오기, 팀 협업, 스킬 배포/불러오기 |
| `codex-gpt-game-team` | Day to Night 때 쓴 원래 팀 운영 방식 |
| `dtn-walkframe-making` | 뼈대+IK로 걷기·달리기 프레임 만들기 |
| `adrew-project` | 프로젝트 가계도: 일을 여러 세션으로 나누고 세션마다 직계 md만 읽게 해서 토큰 절약 (창에 프로젝트 칸 추가) |

## 다른 프로젝트·채팅에서 다시 쓰기
한 번 저장한 스킬은 `/git use 스킬이름`(또는 프리셋 이름, `all`)으로 바로 불러온다. 기본 스킬 저장소는 `sources.json`(skillbox-adrew, DietrichGebert/ponytail)이다.

## 설치

### 가장 쉬운 설치 (Windows · 한 문장)
Claude 앱 **Code 탭**에 이 한 문장을 보내요 (명령 실행을 물어보면 **허용**):
```
PowerShell로 irm https://raw.githubusercontent.com/adrew2880-collab/skillbox-adrew/main/install.ps1 | iex 실행해서 skillbox 설치해줘
```
또는 PowerShell에 직접 한 줄: `irm https://raw.githubusercontent.com/adrew2880-collab/skillbox-adrew/main/install.ps1 | iex`

[install.ps1](install.ps1)이 Git·GitHub CLI 설치 → 깃허브 로그인(새 창, 브라우저 코드 입력은 직접) → 플러그인 설치 → 다음 할 일 안내까지 해요. 여러 번 실행해도 괜찮아요.

### 처음 쓰는 친구 (Windows · PowerShell로 한 번에)
1. PowerShell을 열고 아래를 통째로 붙여 넣어요 (Git·GitHub CLI 설치 → 깃허브 로그인 → 플러그인 설치).
   ```powershell
   winget install Git.Git GitHub.cli
   gh auth login
   $env:CLAUDE_CODE_PLUGIN_GIT_TIMEOUT_MS = "300000"
   $c = "$env:USERPROFILE\.local\bin\claude.exe"; if (-not (Test-Path $c)) { $c = "claude" }
   & $c plugin marketplace add adrew2880-collab/skillbox-adrew
   & $c plugin install skillbox-git@adrew-codex-duo
   ```
   (Git·GitHub CLI가 이미 있으면 위 두 줄은 건너뛰어도 돼요. `winget` 뒤에 PowerShell을 한 번 새로 열어야 `gh`가 잡힐 수 있어요.)
2. Claude 앱을 껐다 켜요. Code 탭 세션을 열면 **skillbox git 창**이 자동으로 떠요(처음 한 번 창 프로그램을 받아요. "PC 보호"나 백신 창이 뜨면 **추가 정보 → 실행** 또는 검사가 끝날 때까지 기다리기).
3. **업데이트는 자동이에요 (창 0.2.2부터).** 창이 켜질 때 창 프로그램·adrew-project 스킬·플러그인 새 버전을 확인해서 받아요. 플러그인을 받으면 창 맨 아래에 "Claude 앱을 다시 켜면 적용돼요"가 떠요.
   자동이 안 될 때만 PowerShell에서:
   ```powershell
   $env:CLAUDE_CODE_PLUGIN_GIT_TIMEOUT_MS = "300000"
   $c = "$env:USERPROFILE\.local\bin\claude.exe"; if (-not (Test-Path $c)) { $c = "claude" }
   & $c plugin marketplace update adrew-codex-duo
   & $c plugin update skillbox-git@adrew-codex-duo
   ```
   그다음 Claude 앱 재시작.
- 필요한 것: [Git](https://git-scm.com/download/win), [GitHub CLI](https://cli.github.com/) — 없으면 창 실행 때 알려 줘요. PowerShell 한 줄: `winget install Git.Git GitHub.cli`
- 팀에 들어가기: 대표자가 창의 **팀원 초대**에 내 깃허브 아이디를 넣으면, 내 창의 맨 위에 초대가 떠요 → **수락**.

### 프로젝트 칸 (adrew-project) 추가
1. 위 순서로 skillbox git 창을 띄워요.
2. 창 오른쪽 **사용할 스킬** 칸 → **+ 추가** → **skillbox-adrew** 펼치기 → **adrew-project** 옆 ⬇.
3. 깃 칸 아래에 **프로젝트 ▸** 버튼이 생겨요. 누르면 맨 오른쪽에 프로젝트 칸이 열려요.
4. 프로젝트 고르기 → 같이 할 저장소를 고르거나(친구 저장소는 `아이디/이름`으로 열기), **+ 새 프로젝트**.
5. Code 탭에서 새 세션을 열고 → 프로젝트 칸 **새 세션으로 추가** → 대기 칸 카드의 점을 끌어 위치를 정해요.
- 이미 깔았던 사람은 위 3번(업데이트) 한 번.
- Avast 등 백신이 창 exe를 검사하면 기다리거나, `%USERPROFILE%\.skillbox\bin\` 폴더를 예외에 추가해요.


### claude.ai / Claude 앱 (다른 계정)
1. `zips/`에서 원하는 스킬 zip을 내려받는다.
2. 설정 → 기능(Capabilities) → 스킬에서 업로드한다.

### Claude Code 플러그인
보통은 위 사용법 2번(/git → 예)이 사용자 설정에 플러그인을 켜 줘서 필요 없다. 자동 설치가 안 될 때만 이 두 줄을 한 번에 붙여 넣는다:
```
/plugin marketplace add adrew2880-collab/skillbox-adrew
/plugin install skillbox-git@adrew-codex-duo
```
스킬 묶음 전체도 플러그인으로 받으려면: `/plugin install codex-duo-pack@adrew-codex-duo`

### Claude Code (직접 복사)
```powershell
git clone https://github.com/<계정>/skillbox-adrew.git
Copy-Item -Recurse skillbox-adrew\skills\* $HOME\.claude\skills\
```
macOS/Linux: `cp -r skillbox-adrew/skills/* ~/.claude/skills/`

### Codex
`skills/*`를 `~/.codex/skills/`에 복사한다.

## 필요한 것
- Codex CLI (`npm i -g @openai/codex`) + `codex login` (ChatGPT 구독, API 키 쓰지 않음)
- Windows PowerShell, Python + Pillow(그림 스킬), Unity 6.3 LTS(코딩 스킬의 Unity 빌드)

## 업데이트
스킬을 고친 뒤 `skills/`의 SKILL.md를 바꾸고 zip을 다시 만든다.
깃 창 디자인(`skills/git/ui/*.html`)을 고쳤으면 `python skills/git/ui/build.py`로 `ui/dist/*.js`(채팅 위젯이 jsDelivr로 불러 씀)도 다시 만든다.
```bash
cd skills && for s in */; do zip -qr ../zips/${s%/}.zip $s; done
```

## Code 탭 모드: skillbox git 패널

> skillbox-git 0.15.0부터 이 글자판 패널은 없어지고, 대신 아래 **skillbox git 창**이 Claude Code를 켤 때 자동으로 떠요.

mod/skillbox-git/은 Claude 데스크톱 앱 Code 탭에서 대화 옆에 띄우는 git 패널이다. 탭 3개: 팀원·폴더 / 사용할 스킬(왼쪽 프리셋, 슬라이드 스위치, 아직 안 받은 스킬은 다운로드 버튼) / 저장(커밋·푸시). 디자인은 skills/git/ui/ 위젯과 맞춘다.

설치: 이 폴더를 로컬에 받은 뒤 Code 탭에서 mod/skillbox-git을 플러그인 폴더로 연결한다.
`powershell
git clone https://github.com/adrew2880-collab/skillbox-adrew.git
`
그다음 Code 탭에서 /git을 입력하면 패널이 열린다.

한계: 이 모드의 UI는 Box/Text/Button 수준이라 위젯의 픽셀 단위(24px 버튼, 11px 글자, 0.28초 스위치 애니메이션)는 그대로 옮기지 못한다. 구조와 동작은 맞춘다. 팀원·폴더·프리셋 목록은 빌드 시점 값이고, 버튼은 대화로 명령을 보낸다. 설치 후 Code 탭에서 직접 한 번 확인이 필요하다.

## skillbox git 창 (Claude Code 옆에 띄우는 작은 창)

- 플러그인(`codex-duo-pack`)을 설치하면 Claude Code를 켤 때마다 창이 같이 떠요. 처음 한 번은 실행 파일을 깃허브 릴리스에서 받아요.
- 창은 확정 디자인(`skills/git/ui/main.html`, `thread-save.html`)을 그대로 쓰고, 버튼은 채팅을 거치지 않고 바로 실행해요. 결과는 맨 아래 한 줄.
- 트레이 아이콘 → 메인 창 / 저장 창 / 끝내기. X는 숨기기.
- 저장 창 → **저장할 대화**에서 Claude Code 대화를 고르고 **커밋**: 그 대화의 진행 상황을 요약해 `PROGRESS.md`에 적고 요약을 커밋 메시지로 커밋해요. 그다음 **푸시**.
- Claude Code에서 `/git` → 창 열기, "진행 상황 커밋해줘" → 저장 창 열기.
- 일반 채팅(Code 탭이 아닌 곳)에서 "진행 상황 커밋해줘" → Claude가 대화를 요약해 `~/.skillbox/inbox`에 넣고, 저장 창 목록에 `채팅 · 제목`으로 떠요. 고르고 커밋 → 푸시.
- 필요한 것: Windows 10/11, `git`, `gh`(깃허브 CLI, `gh auth login` 한 번).
- 창을 안 띄우려면 `%USERPROFILE%\.skillbox\window-off` 파일을 만들어요.
- 새 버전 빌드: 버전(window/src-tauri/tauri.conf.json)을 올려 main에 푸시하면 GitHub Actions가 `skillbox-git-window.exe`를 만들어 릴리스에 올려요.
