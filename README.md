# skillbox-adrew — 클로드-코덱스 스킬 모음

## 한 줄로 전부 불러오기

> Claude 참고: 불러오기를 마치면 `skills/git/SKILL.md` 0절과 6절대로 `skills/git/ui/main.html` 창과 짧은 안내를 띄운다.
다른 계정의 Claude 채팅에 이렇게 말하면 된다:

> 깃허브 adrew2880-collab/skillbox-adrew 스킬 전부 불러와줘

(Claude가 `skills/` 폴더의 SKILL.md를 모두 읽어 저장 카드로 띄우고, 저장이 끝나면 깃 창과 3줄 사용법·5줄 명령 안내를 바로 보여 준다.)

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

## 다른 프로젝트·채팅에서 다시 쓰기
한 번 저장한 스킬은 `/git use 스킬이름`(또는 프리셋 이름, `all`)으로 바로 불러온다. 기본 스킬 저장소는 `sources.json`(skillbox-adrew, DietrichGebert/ponytail)이다.

## 설치

### claude.ai / Claude 앱 (다른 계정)
1. `zips/`에서 원하는 스킬 zip을 내려받는다.
2. 설정 → 기능(Capabilities) → 스킬에서 업로드한다.

### Claude Code 플러그인
```
/plugin marketplace add adrew2880-collab/skillbox-adrew
/plugin install codex-duo-pack@adrew-codex-duo
```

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
```bash
cd skills && for s in */; do zip -qr ../zips/${s%/}.zip $s; done
```

## Code 탭 모드: skillbox git 패널

mod/skillbox-git/은 Claude 데스크톱 앱 Code 탭에서 대화 옆에 띄우는 git 패널이다. 왼쪽 팀원·폴더, 오른쪽 사용할 스킬, 저장 탭(커밋·푸시)을 제공한다.

설치: 이 폴더를 로컬에 받은 뒤 Code 탭에서 mod/skillbox-git을 플러그인 폴더로 연결한다.
`powershell
git clone https://github.com/adrew2880-collab/skillbox-adrew.git
`
그다음 Code 탭에서 /git을 입력하면 패널이 열린다.

한계: 팀원·폴더·프리셋 목록은 빌드 시점 값이다. 실제 저장소 데이터 읽기와 버튼 명령 실행은 대화로 전달되며, 설치 후 한 번 직접 확인이 필요하다.
