# 클로드-코덱스 스킬 모음

Claude를 머리(대화·설계·리뷰)로, Codex CLI를 몸(코딩·빌드·그림 생성)으로 쓰는 스킬들이다.

| 스킬 | 용도 |
|---|---|
| `codex-duo-code` | 코딩: 명령 세트 + Codex 세션 이어쓰기 + Unity 빌드 + 깃 연동 |
| `codex-duo-art` | 그림: 정밀 수정 표시본, 2×2 시안, 코드 후처리, 한도·정책 대응 |
| `codex-gpt-game-team` | Day to Night 때 쓴 원래 팀 운영 방식 |
| `dtn-walkframe-making` | 뼈대+IK로 걷기·달리기 프레임 만들기 |

## 설치

### claude.ai / Claude 앱 (다른 계정)
1. `zips/`에서 원하는 스킬 zip을 내려받는다.
2. 설정 → 기능(Capabilities) → 스킬에서 업로드한다.

### Claude Code (PC)
```powershell
git clone https://github.com/<계정>/claude-codex-skills.git
Copy-Item -Recurse claude-codex-skills\skills\* $HOME\.claude\skills\
```
macOS/Linux: `cp -r claude-codex-skills/skills/* ~/.claude/skills/`

## 필요한 것
- Codex CLI (`npm i -g @openai/codex`) + `codex login` (ChatGPT 구독, API 키 쓰지 않음)
- Windows PowerShell, Python + Pillow(그림 스킬), Unity 6.3 LTS(코딩 스킬의 Unity 빌드)

## 업데이트
스킬을 고친 뒤 `skills/`의 SKILL.md를 바꾸고 zip을 다시 만든다.
```bash
cd skills && for s in */; do zip -qr ../zips/${s%/}.zip $s; done
```
