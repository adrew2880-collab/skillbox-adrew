---
name: "codex-duo-art"
description: "클로드-코덱스 그림: Codex 이미지 생성으로 게임 그림을 만들고, 사용자 수정 요청을 정확히 반영하며, 이미지 한도·정책에 덜 걸리고 세션을 이어 써서 토큰을 줄일 때 사용."
---

# 클로드-코덱스 그림 (강화판)

`codex-gpt-game-team` 6절(GPT 그래픽 생성)을 대신하는 강화판이다.
- Claude가 사용자와 대화하고, 스펙을 정하고, 결과를 검사한다.
- Codex가 그림 생성, 후처리, 수치 검사를 맡는다.
- 실행기는 `codex-duo-code`의 `tools\cc.ps1`과 AGENTS.md를 같이 쓴다. 없으면 그 스킬 2~4절대로 먼저 만든다.
- 걷기·달리기 같은 프레임 애니메이션은 이미지 생성으로 한 장씩 만들지 않는다. `dtn-walkframe-making`(뼈대+IK) 방식을 쓴다.

참고: oakplank/gpt-image-bridge(codex exec로 image_generation 호출, ChatGPT 구독 사용), amElnagdy/delegate-skills(세션 이어쓰기).

## 0. 폴더와 초기 구성 (ART-INIT, 한 번)
`cc.ps1 -Set ART-INIT -New -Lane art-setup -Effort low`. Codex가 다음을 만든다.
- `art/spec/<asset>.md`: 스펙 카드(1절)
- `art/src/`: 생성 원본(덮어쓰기 금지, `<asset>_v<번호>.png`)
- `art/work/`: 후처리 중간본
- `art/final/`: 합격본과 `manifest.json`
- `art/queue.md`: 대기 작업
- `art/prompts.log`
- `art/NOTES.md`: 실제로 해 보고 알게 된 것. 예: 이미지 편집이 되는지, 세션을 이어갈 때 `-i`가 되는지
- `tools/art.py`(Python+Pillow, 하위 명령 4개):
  - `grid <img> <out>`: 8×8 칸에 A1~H8 좌표를 그린 미리보기(긴 변 512px)
  - `mark <img> <json> <out>`: 번호 붙은 빨간 상자나 화살표 표시본
  - `compare <a> <b> <out>`: 전/후 나란히 놓고 같은 격자를 그린 비교본(긴 변 768px)
  - `check <img> <spec>`: 크기, 투명도, 팔레트 거리, 실루엣 경계상자, 발 기준선을 한 줄로 출력
  - `fix <img> <ops.json> <out>`: 최근접 축소, 팔레트 양자화, 색 바꾸기, 1px 외곽선, 배경 제거, 앵커 맞춤 자르기, 좌우 반전, 격자 자르기
- AGENTS.md에 아래 2절의 Art Sets 블록을 붙인다.

## 1. 스펙 카드: 모양이 흔들리지 않게 고정하기
에셋마다 `art/spec/<asset>.md`에 고정값을 적는다. 프롬프트는 항상 이 카드와 이번에 바꿀 것만으로 조립한다.
```
id: skel_hero   canvas: 64x64   body: ~40px tall   anchor(발): (32,56)
view: side, facing right   light: top-left   outline: 1px dark, no AA
palette: #1a1420 #3b2f45 #6b5b7a #c9c2b8 #e8e2d6 #7a1f2b (최대 16색)
style: crisp dark-fantasy pixel art, chunky readable silhouette, limited palette, hard shading 2-3 tones
keep: 머리 크기 비율, 갈비뼈 3줄, 왼손 녹슨 검
never: text, logo, watermark, gradient background, blur, extra limbs
```
- 사용자가 합격시킨 특징은 `keep`에 바로 추가한다. 다음 수정에서 그 특징이 사라지지 않게 하기 위해서다.

## 2. AGENTS.md에 붙일 Art Sets
```markdown
## Art Sets
- ART-NEW <asset> [n=1|4]: art/spec/<asset>.md로 영어 프롬프트 조립 → image_generation 도구를 반드시 호출(스크립트·curl·직접 그린 PNG로 대신 금지). n=4면 "2x2 grid of 4 distinct variants, same scale, flat #00ff00 background" 한 장. art/src/<asset>_v<번호>.png로 저장, prompts.log 기록 → art.py check·grid 실행.
- ART-EDIT <asset> <번호 붙은 수정 목록>: 기준 이미지와 mark 표시본을 열어 본다. 표시된 번호만 고치고 keep과 나머지는 그대로 둔다. 가능하면 기준 이미지를 편집 입력으로 쓰고, 안 되면 기준 이미지를 참고해서 다시 만든다(어느 쪽이었는지 Report에 적기). 새 버전으로 저장 → compare.
- ART-FIX <asset> <ops>: 이미지 생성 없이 art.py fix로만 처리(색·크기·외곽선·정렬·자르기·반전). → compare.
- ART-SHEET <asset>: 합격 프레임들을 시트로 합치고 manifest(프레임 위치, 앵커, fps, 손 소켓) 갱신.
- Art Report(8줄 이내): STATUS(OK|REFUSED|IMG_LIMIT|FAIL), FILE, MODE(edit|regen|code), CHECK 한 줄, COMPARE 경로, ASK. REFUSED면 거절 사유를 한 줄로 그대로.
```

## 3. 생성과 코드 처리 나누기 (한도 아끼는 핵심)
이미지 생성은 한도를 쓰고 결과가 매번 달라진다. 코드 처리는 한도를 쓰지 않고 정확하다. 그래서 먼저 코드로 할 수 있는지 따진다.

| 요청 | 방법 |
|---|---|
| 색 바꾸기, 팔레트 맞추기, 밝기·대비 | ART-FIX |
| 크기, 위치, 기울기, 좌우 반전, 여백, 발 위치 맞추기 | ART-FIX |
| 외곽선 두께, 배경 지우기, 시트 자르기·합치기 | ART-FIX |
| 부분 모양 변경(투구 추가, 칼을 도끼로), 표정, 자세 | ART-EDIT |
| 새 캐릭터·배경, 분위기 전체 변경 | ART-NEW |
| 걷기·달리기·공격 프레임 | dtn-walkframe-making |

## 4. 새 그림 (ART-NEW)
1. 사용자와 스펙 카드를 정한다. 모르는 칸은 Claude가 기본값을 넣고 한 줄로 알린다.
2. **방향 탐색 단계:** `n=4`로 한 장에 시안 4개를 받는다. 이미지 한도 1회로 시안 4개를 볼 수 있다.
   - `cc.ps1 -Set ART-NEW -Arg "skel_hero n=4" -Lane art-skel_hero -New -Effort low`
   - effort를 low로 두면 Codex가 생각을 덜 해서 빠르고 Codex 토큰도 덜 쓴다.
3. 사용자가 고른 시안을 기준으로 `n=1` 본 생성을 한다. 같은 레인을 이어 쓰므로 "2번 시안으로, 전체 크기로"만 보내면 된다.
4. 프롬프트 규칙:
   - 영어로 쓰고, 큰따옴표는 쓰지 않는다.
   - 캔버스, 몸 크기, 시점, 광원, 팔레트 hex, 배경색을 숫자로 적는다.
   - 글자는 그림에 넣지 않는다. 글자는 나중에 코드나 UI로 넣는다.

## 5. 수정 요청을 정확하게 반영하기 (ART-EDIT)
말로만 "칼을 좀 위로"라고 하면 어긋난다. 위치와 양을 그림 위에 표시해서 넘긴다.
1. **좌표 미리보기:** `art.py grid`로 기준 이미지에 A1~H8 격자를 그려 사용자와 Claude가 같은 좌표로 말한다. 예: "C4의 칼끝".
   - Claude가 사용자 말을 정확히 짚지 못하겠으면 격자 이미지를 보여 주고 칸 이름을 물어본다.
2. **번호 표시본:** Claude가 수정할 곳을 JSON으로 정한다. 예: `[{"n":1,"box":"C3:D4","note":"helmet"}]`. `art.py mark`로 빨간 상자와 번호를 그린다.
3. **수정 목록은 숫자로, 한 번에 2개까지만 쓴다.** 많이 바꿀수록 다른 곳이 망가진다.
   - 좋은 예: "① C3:D4 해골 머리에 뿔 2개 달린 녹슨 투구, 머리 크기는 그대로 ② 칼을 8px 위로, 각도 +15°"
   - 그대로 둘 것도 꼭 적는다: "나머지 픽셀, 팔레트, 자세, 크기 유지"
4. **실행:** 같은 레인에서 이어 간다(`-New` 없이). 바뀐 부분만 보낸다.
   ```
   cc.ps1 -Set ART-EDIT -Arg "skel_hero v3 ①투구 ②칼 8px 위" -Lane art-skel_hero -Image art\src\skel_hero_v3.png,art\work\v3_mark.png -Effort low
   ```
   - 세션을 이어갈 때 `-i`가 안 되면 cc.ps1이 이미지 경로를 프롬프트에 적는다. Codex가 직접 열어 본다.
   - 편집이 됐는지 재생성이었는지(MODE)를 `art/NOTES.md`에 쌓는다. 다음부터는 결과가 더 잘 나온 방식을 쓴다.
5. **생성 후 남은 작은 어긋남은 코드로 맞춘다.** 위치, 색, 크기가 남으면 다시 생성하지 않고 ART-FIX로 끝낸다.
6. **엉뚱하게 흘러갈 때:** 세 번 고쳐도 엉뚱하게 바뀌거나 세션이 길어지면 `-New`로 새 세션을 연다.
   - 마지막 합격본과 스펙 카드만 넘긴다. 이전 대화의 흔적이 없어져서 오히려 정확해진다.

## 6. 검사 (Claude 토큰 아끼며)
- Claude는 큰 원본을 보지 않는다. `compare` 비교본 한 장(768px)과 `check` 한 줄만 본다.
- 픽셀 단위 확인이 필요한 부분만 `art.py grid`로 그 칸을 잘라 확대해서 본다.
- 합격 기준:
  - check가 통과한다(크기, 투명 배경, 팔레트 거리, 발 기준선).
  - keep 항목이 유지된다.
  - 수정 번호가 모두 반영됐다.
- 에셋당 생성은 최대 3번이다. 그래도 안 되면 다음 중 하나로 간다.
  - ART-FIX로 할 수 있는 만큼 맞춘다.
  - 코드로 그리는 절차 생성으로 간다. manifest의 `sourceType`에 `procedural`로 적는다.
- 합격본만 `art/final`에 둔다. 원본은 지우거나 덮어쓰지 않는다.

## 7. 제한에 걸리지 않게
**정책(거절) 피하기.** 이름 대신 특징을 쓴다.
- 게임, 웹툰, 작가, 회사 이름 대신 특징으로 쓴다.
  - 예: "Skul 같은" → crisp dark-fantasy pixel art, chunky silhouette, big readable head, 2-3 tone hard shading
- 실존 인물, 로고, 상표, 기존 캐릭터는 넣지 않는다.
- 잔혹 표현은 바꿔 쓴다: blood/gore → dark red magic sparks, defeated pose.
- REFUSED가 나오면 거절 사유를 보고 표현을 한 번만 바꿔 다시 시도한다. 두 번째도 거절되면 사용자에게 사유를 한 줄로 알리고 방향을 묻는다.

**한도 아끼기.**
- 3절 표대로 생성은 꼭 필요할 때만 한다.
- 시안은 2×2 한 장으로 받는다.
- 한 번 호출에 한 장만 만든다. 연속으로 몰아서 호출하지 않는다.
- 합격본은 다시 만들지 않는다.

**`STATUS=IMG_LIMIT`가 나오면:**
- 남은 그림 작업을 `art/queue.md`에 적는다.
- 사용자에게 "이미지 한도가 찼어요(리셋 ○시). 그동안 코드 처리랑 코딩을 진행할게요"라고 한 줄로 알린다.
- ART-FIX, 절차 생성, 코딩(`codex-duo-code`)은 계속 진행한다. 한도가 풀리면 queue부터 처리한다.

**`STATUS=LIMIT`(Codex 전체 한도)가 나오면:**
- 그림 생성은 멈춘다.
- 후처리와 절차 생성은 Claude Code로 직접 한다. art.py는 이미 있으니 실행만 하면 된다.

## 8. 세션과 내부 프로그램
- **레인:** 에셋마다 `art-<asset>` 레인 하나를 쓴다. 생성, 수정, 후처리를 같은 세션에서 이어 하므로 매번 스펙을 다시 설명하지 않는다.
- **내부 프로그램:** Codex는 프로젝트 폴더에서 workspace-write로 돌기 때문에, 같은 세션 안에서 다음을 바로 쓸 수 있다.
  - Python과 Pillow
  - ImageMagick, Aseprite CLI(`aseprite -b`, 설치돼 있을 때)
  - Unity 임포트 설정 스크립트
- 실제로 써 본 도구는 `art/NOTES.md`에 기록한다.

## 9. 사용자 보고 형식
```
🎨 skel_hero v4 (수정 2곳 반영 · 편집 방식)
[비교 이미지]
- 맞는지 봐 주세요: ①투구 모양 ②칼 위치
- 다음: 괜찮으면 final로 옮기고 걷기 프레임 시작
```
- 비교 이미지는 `compare` 결과 한 장만 보낸다(SendUserFile).
- 사용자가 고칠 곳을 말하면 5절 1번의 격자 좌표로 다시 짚는다.