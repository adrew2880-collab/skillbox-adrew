---
name: 'codex-duo-art'
description: '클로드-코덱스 그림: Codex 이미지 생성으로 게임 그림(인간·몬스터·배경·도구 × 일러스트·애니메이션)을 만들고, 수정 요청을 정확히 반영하며, 이미지 한도·정책에 덜 걸리고 세션을 이어 써서 토큰을 줄일 때 사용.'
---

# 클로드-코덱스 그림 (분야별 통합판)

- Claude가 사용자와 대화하고, 스펙과 프롬프트를 정하고, 결과를 검사한다.
- Codex가 그림 생성, 후처리, 수치 검사를 맡는다.
- 실행기는 `codex-duo-code`의 `tools\cc.ps1`과 AGENTS.md를 같이 쓴다. 없으면 그 스킬 2~4절대로 먼저 만든다.
- **분야표(0절)로 들어갈 곳을 고른다.** 분야는 인간·몬스터·배경·도구이고, 형태는 일러스트·애니메이션이다. 그다음 공통 절(1~7절)과 해당 분야 절(8~11절)만 읽는다.

참고한 공개 자료:
- OpenAI GPT Image 프롬프트 가이드
- 0x0funky/agent-sprite-forge(generate2dsprite: master still, NEAR/FAR, 키 색, 앵커 템플릿)
- openai/plugins sprite-pipeline
- zeveck/anim8gen
- oakplank/gpt-image-bridge
- OpenAI 커뮤니티의 스프라이트 시트 스레드

## 0. 분야표 (여기서 시작)
| 분야 | 일러스트(정지 그림) | 애니메이션(프레임) |
|---|---|---|
| 인간 | 8절 A: 마스터 스틸, 초상, 턴어라운드 | 8절 B + 6절: 뼈대 포즈 가이드 → 칠하기 |
| 몬스터 | 9절 A: 실루엣 먼저, 마스터 스틸 | 9절 B + 6절: 이동 방식별 위상표, 공격 예고 프레임 |
| 배경 | 10절 A: 레이어, 타일, 원경 | 10절 B: 루프 요소(불·물·빛)만 프레임, 카메라 이동은 엔진에서 |
| 도구(무기·아이템·소품·이펙트) | 11절 A: 아이콘 시트, 손 소켓 축 | 11절 B: 이펙트 2×2, 투사체, 소품 동작 |

**기본 추천 경로:**
- 새 캐릭터는 마스터 스틸 1장을 먼저 합격시킨다. 모든 동작과 변형은 그 마스터를 첫 번째 참고 이미지로 넣어서 만든다.
- 이동 애니메이션(걷기·달리기)은 다음 둘 중 하나로 만든다.
  - 뼈대+IK 절차 생성(`dtn-walkframe-making`)
  - 그 뼈대로 만든 포즈 가이드를 넣고 이미지 생성으로 칠하기
- 맨 텍스트로 "걷는 8프레임"만 요청하지 않는다.

## 1. 폴더와 초기 구성 (ART-INIT, 한 번)
`cc.ps1 -Set ART-INIT -New -Lane art-setup -Effort low`. Codex가 다음을 만든다.

**폴더와 파일:**
- `art/spec/<asset>.md`: 스펙 카드(2절)
- `art/src/`: 생성 원본(덮어쓰기 금지)
- `art/work/`: 후처리 중간본
- `art/final/`: 합격본 + `manifest.json`
- `art/guide/`: 포즈 가이드, 앵커 템플릿
- `art/queue.md`, `art/prompts.log`
- `art/NOTES.md`: 실제로 해 보고 알게 된 것. 예: 편집이 되는지, 세션을 이어갈 때 `-i`가 되는지, 어떤 표현이 거절됐는지

**`tools/art.py`(Python+Pillow) 하위 명령:**
- `grid`: A1~H8 좌표 미리보기
- `mark`: 번호 붙은 빨간 상자 표시본
- `compare`: 전/후 나란히 놓은 비교본(긴 변 768px)
- `check`: 크기·투명도·팔레트 거리·경계상자·발 기준선을 한 줄로
- `fix`: 최근접 축소, 팔레트 양자화, 색 교체, 1px 외곽선, 키 색 제거, 앵커 맞춤 자르기, 반전, 격자 자르기
- `anchor <master> <rows> <cols> <out>`: 마스터를 칸마다 같은 크기·같은 발선으로 복제한 템플릿
- `pose <pose.json> <rig.json> <out>`: 자세표로 그린 막대 인형. NEAR 팔다리는 주황, FAR 팔다리는 파랑, 몸통은 회색, 발선은 초록
- `onion <frames...> <out>`: 전후 프레임을 반투명으로 겹친 오니언 스킨
- `strip <frames...> <out>`: 발선과 프레임 경계를 그린 2~4배 확대 스트립
- `tile <img> <out>`: 3×3 반복 미리보기(이음매 검사)
- `seam <img> <out>`: 좌우·상하 이음매 블렌드
- `loopcheck <frames...>`: 첫/끝 프레임 차이, 반주기 차이(0~3과 4~7이 같으면 경고), 몸 높이 변동(CV)을 한 줄로

AGENTS.md에는 3절의 Art Sets 블록을 붙인다.

## 2. 스펙 카드 (모든 분야 공통, 흔들림 방지)
```
id: skel_hero   kind: human|monster|bg|tool   form: illust|anim
canvas: 64x64(게임 크기) / 생성은 1024 정사각   body: ~40px tall   anchor(발): (32,56)
view: side elevation, facing RIGHT (forward=RIGHT edge, back=LEFT edge)
camera: orthographic, locked, eye level, no perspective, no zoom, no pan
light: top-left   outline: 1px dark, no AA   finish: pixel | HD
palette: #1a1420 #3b2f45 #6b5b7a #c9c2b8 #e8e2d6 #7a1f2b (최대 16색)
key: #FF00FF (디자인에 분홍·보라가 있으면 #00FF00)
identity_recap: (정체성 묘사 2~3문장, 모든 프롬프트에 그대로 복사)
keep: 머리 크기 비율, 갈비뼈 3줄, 왼손 녹슨 검
never: text, logo, watermark, gradient background, checkerboard, extra limbs, turning around
```
- `identity_recap`은 한 글자도 바꾸지 않고 매번 붙인다. "같은 스타일로" 같은 말은 흐려지기 쉬우니 중요한 조건은 매번 다시 적는다. OpenAI 가이드도 "same style as before" 같은 표현은 흐려질 수 있으니 핵심 제약을 다시 적으라고 한다.
- 사용자가 합격시킨 특징은 바로 `keep`에 추가한다.

## 3. AGENTS.md에 붙일 Art Sets
```markdown
## Art Sets
- ART-NEW <asset> [n=1|4]: spec 카드로 프롬프트 조립(4절 순서) → image_generation 도구를 반드시 호출(스크립트·curl·직접 그린 PNG로 대신 금지). n=4면 2x2 시안 한 장. art/src/<asset>_v<번호>.png 저장, prompts.log 기록 → art.py check·grid.
- ART-EDIT <asset> <번호 붙은 수정>: FIRST=기준 이미지, SECOND=mark 표시본. "Reproduce the FIRST image exactly ... THE ONLY CHANGE: ..." 형식. 한 번에 1~2개만. 결과 → compare.
- ART-FIX <asset> <ops>: 생성 없이 art.py fix만 → compare.
- ART-ANIM <asset> <action>: FIRST=마스터, SECOND=anchor 템플릿, THIRD=pose 가이드(있으면). 6절 규칙으로 시트 생성 → fix로 키 제거·격자 자르기·발 맞춤 → onion·strip·loopcheck.
- ART-SHEET <asset>: 합격 프레임을 시트로, manifest(프레임 위치, 앵커, fps, 손 소켓, sourceType) 갱신.
- Art Report(8줄 이내): STATUS(OK|REFUSED|IMG_LIMIT|FAIL), FILE, MODE(edit|regen|code|procedural), CHECK 한 줄, 검사 이미지 경로, ASK. REFUSED면 거절 사유 한 줄 그대로.
```

## 4. 프롬프트 공통 규칙 (조사 결과)
**순서:** 용도·캔버스 → 스타일(finish) → 피사체(identity_recap) → 방향 → 구도(여백 %) → 금지 → 배경 키.
- **순서 정하기:** OpenAI는 피사체, 용도, 구도, 비율, 배치 조건을 먼저 밝히고, 복잡하면 scene·subject·details·constraints 순서로 나눠 쓰라고 한다.
- **finish 한 줄:**
  - 픽셀: `premium 16-bit pixel art, crisp chunky pixels, limited palette, strong dark outline, 3-tone cel shading, no smooth gradients, no blur`
  - HD: `clean high-resolution 2D game art, crisp edges, dark outline, cel shading, no photo-realism, no 3D render look`
- **방향은 세 번 적는다:** `FACING RIGHT: face, gaze and chest turn to the RIGHT edge; forward is RIGHT, back toward the LEFT edge`.
  - gpt-image-2는 왼쪽·오른쪽 팔다리를 헷갈려서, "왼다리"를 캐릭터 기준이 아니라 화면 왼쪽 다리로 받아들이기도 한다.
  - 그래서 왼쪽·오른쪽 대신 NEAR(카메라 쪽)·FAR(뒤쪽)로 부른다(6절).
- **구도는 퍼센트로 적는다:** `top of figure ~14% below the top edge, lowest point ~14% above the bottom, centred, nothing touching the edges`.
  - sprite-forge 기록에 따르면 14%로 요청한 투구 끝이 7%에 나왔다. 생성기는 요청보다 크게 그리는 경향이 있으니 여백을 넉넉히 주고, 나머지는 fix로 맞춘다.
- **금지 목록:** `No text, no letters, no numbers, no logo, no watermark, no UI, no border, no grid`.
- **배경 키:** `Background: solid flat pure magenta #FF00FF everywhere outside the subject, no shadow, no ground, no glow`.
  - 반투명 빛이나 오라는 키를 뺄 때 지저분해지므로 `solid fully opaque pixels`라고 같이 적는다.
  - 투명 배경을 요청할 때는 바둑판무늬를 그려 넣기도 하니 조심한다. OpenAI 가이드는 "no solid backdrop, checkerboard, scenery, or shadow"라고 쓰고, 그려진 바둑판은 진짜 투명이 아니라고 한다. 결과는 알파 채널을 직접 확인한다.
- **참고 이미지는 번호와 역할을 적는다.** 예: `FIRST = identity (copy exactly), SECOND = layout/scale guide only, do NOT copy its pose details`. OpenAI 가이드도 입력 이미지마다 번호를 붙이고 subject·style·background 같은 역할을 정하라고 한다.
- **이름 대신 특징:** 게임·웹툰·작가·회사 이름은 쓰지 않고 특징으로 묘사한다(정책 거절 회피, 7절).

## 5. 정밀 수정 (모든 분야 공통)
1. **좌표:** `art.py grid`로 A1~H8 격자를 그려 사용자와 같은 좌표로 말한다.
2. **표시본:** 고칠 곳을 JSON으로 정하고(`[{"n":1,"box":"C3:D4","note":"helmet"}]`) `art.py mark`로 번호 상자를 그린다.
3. **편집 프롬프트:** `Reproduce the FIRST image exactly: same figure, same size and position (top ~13% from top edge ...), same pose, same <identity_recap>. THE ONLY CHANGE: ①... ②... Everything else stays exactly as in the FIRST image.`
   - OpenAI 가이드는 "change only X"를 쓰고 지킬 것(정체성, 형태, 배치, 조명)을 나열하라고 한다.
   - 편집할 때는 품질(complexity)을 낮게 둔다. 가이드에 따르면 low는 주변 디테일을 유지하는 국소 편집에 맞다.
4. **한 번에 1~2개만, 숫자로 적는다.** 좋은 예: "칼 8px 위, +15°".
5. **결과가 괜찮은데 작은 흠만 있으면 다시 뽑지 않고 편집한다.**
6. **바뀌면 안 되는 부분은 합성으로 지킨다.** 생성 결과에서 수정한 부분만 원본에 합성한다(ART-FIX). OpenAI 가이드도 반복 편집이 지키려던 디테일을 바꿀 수 있으니, 픽셀 단위로 같아야 하는 곳은 승인된 편집 부분만 원본에 합성하라고 한다.
7. **세션 정리:** 세 번 고쳐도 엉뚱하게 흐르면 `-New`로 새 세션을 열고 마지막 합격본과 스펙 카드만 넘긴다.

## 6. 애니메이션을 자연스럽게 만드는 규칙 (인간·몬스터 공통 핵심)
**왜 AI 애니메이션이 어색해지나:**
- 팔다리 앞뒤를 헷갈린다(NEAR/FAR 혼동).
- 반주기를 복사한다(두 다리가 같은 쪽으로 나감).
- 프레임마다 키와 디자인이 흔들린다.
- 카메라가 줌이나 회전을 하거나 캐릭터가 돌아서는, 현실에서 보기 힘든 모습이 나온다.

**어색함을 막는 6가지 장치:**
1. **카메라 고정을 명시한다.** 모든 동작 프롬프트에 다음을 넣는다.
   - `orthographic side view, camera locked: no zoom, no pan, no rotation, same framing in every cell`
   - `FACING RIGHT the entire time, never turning around`
   - OpenAI 가이드도 루프 애니메이션은 돌아올 시작 자세를 정하고, 카메라가 움직이는지를 밝히라고 한다.
   - 카메라 이동(따라가기, 흔들림, 줌)은 그림에 넣지 않는다. Unity Cinemachine, 화면 흔들림, 패럴랙스로 엔진에서 처리한다.
   - 방향 전환은 좌우 반전이나 별도의 전환 프레임 2~3장으로 만든다.
2. **팔다리는 NEAR/FAR + 색으로 구분한다.**
   - 프롬프트에서는 왼쪽·오른쪽 대신 NEAR와 FAR를 쓴다.
   - FAR 팔다리는 한 단계 어둡게 칠하라고 적는다.
   - sprite-forge의 실험에서 왼쪽·오른쪽으로 요청한 달리기 시트는 8프레임 모두 NEAR 다리가 앞에 나와서 두 반주기가 똑같아 보였다. 그래서 카메라 쪽 다리는 NEAR, 뒤쪽 다리는 FAR로 깊이 기준 이름을 쓴다.
3. **포즈 가이드를 직접 만들어 넣는다(가장 효과가 크다).**
   - `dtn-walkframe-making`의 자세표와 IK로 `art.py pose`를 돌려 막대 인형을 만든다. NEAR는 주황, FAR는 파랑이다.
   - 그 막대 인형을 세 번째 참고 이미지로 넣는다: `THIRD image = pose guide: copy only joint positions; orange limbs are NEAR, blue limbs are FAR; do not draw the stick lines`.
   - 생성기는 관절 위치를 따라 칠하기만 하므로 팔다리 순서가 지켜진다. 참고 이미지와 포즈 시퀀스를 함께 조건으로 쓰는 방식은 연구에서도 쓰인다. Sprite Sheet Diffusion 연구는 참고 이미지가 외형을 정하고 포즈 시퀀스가 동작을 정하게 한다.
4. **앵커 템플릿으로 크기와 발선을 고정한다.** `art.py anchor`로 마스터를 칸마다 같은 크기·같은 발선에 놓은 템플릿을 SECOND로 넣는다. 크기가 흔들리거나 몸이 떠오르는 것을 막는다.
5. **한 동작은 한 시트로 만든다.** 프레임을 하나씩 따로 뽑으면 디자인이 흔들리므로, 한 동작의 위상을 한 장에 모아 생성한다.
   - openai/plugins의 sprite-pipeline도 승인된 프레임 하나를 기준으로 전체 스트립을 한 번에 만든다. 프레임 단위 생성은 너무 쉽게 흐트러지기 때문이다.
   - 다만 한 장에 너무 많이 넣으면 자세가 반복된다. 커뮤니티에서도 전체 시트를 한 번에 요청하면 같은 포즈가 반복되거나 덜 채워진 결과가 자주 나온다고 한다.
   - 그래서 한 시트는 동작 하나, 8칸 이하(2×4)로 하고, 틀린 프레임만 5절 편집으로 고친다.
6. **위상을 칸마다 글로 적는다.**
   - 걷기 2×4: 0 NEAR contact → 1 down → 2 passing → 3 up, 4~7은 NEAR와 FAR를 바꿔서 같은 순서. 걷기는 항상 한 발이 땅에 있고, 4~7은 0~3과 달라야 한다.
   - 루프는 `starts AND ends in the same pose`라고 적는다.
   - 팔은 다리와 반대로 흔들린다.
   - 머리카락·망토는 반 박자 늦게 흔들린다.

**루트 선택:**
- 걷기·달리기·점프: 뼈대+IK 절차 생성(`dtn-walkframe-making`)이 가장 안정적이다. 색과 질감까지 원하면 포즈 가이드+칠하기를 쓴다.
- 공격·시전·피격: 2×2~2×3 시트, 마스터+앵커+포즈 가이드를 넣는다.
- idle: 2×2, 숨쉬기 1px 정도.
- 사이 프레임: 생성이나 블렌드로 만든 사이 프레임을 새로 그린 프레임처럼 보고하지 않는다. 사이가 필요하면 자세표에 키를 추가해서 다시 그린다.

**검사(Codex가 돌리고 Claude는 결과 한 줄과 스트립 한 장만 본다):**
- `loopcheck`: 반주기 차이, 첫/끝 차이, 몸 높이 CV 0.08 이하
- `onion`: 디딤 발이 미끄러지지 않는지, 무릎이 반대로 꺾이지 않는지
- `strip`: 발선이 맞는지, FAR가 어둡게 구분되는지, 실루엣과 키가 일정한지
- 엔진에서는 애니 속도를 이동 속도에 맞춘다: `animator.speed = clamp(|vx|/기준속도, 0.6, 1.5)`

## 7. 제한에 걸리지 않게
**정책(거절) 피하기:**
- 고유명사 대신 특징으로 쓴다.
  - 예: 유명한 해골 주인공 액션 게임 같은 느낌 → `crisp dark-fantasy pixel art, chunky silhouette, big readable head, 2-3 tone hard shading`
- 실존 인물, 로고, 기존 캐릭터는 넣지 않는다.
- 잔혹 표현은 바꾼다: blood/gore → `dark red magic sparks`, `defeated pose`.
- REFUSED가 나오면 표현을 한 번만 바꿔 다시 시도한다. 두 번째도 거절되면 사유를 한 줄로 알리고 방향을 묻는다.

**생성과 코드 처리 나누기:** 이미지 생성은 한도를 쓰고 매번 결과가 달라진다. 코드 처리는 한도를 쓰지 않고 정확하다.
| 요청 | 방법 |
|---|---|
| 색 바꾸기, 팔레트 맞추기, 밝기·대비 | ART-FIX |
| 크기, 위치, 기울기, 좌우 반전, 여백, 발 위치 맞추기 | ART-FIX |
| 외곽선 두께, 키 색 제거, 시트 자르기·합치기, 이음매 | ART-FIX |
| 부분 모양 변경(투구 추가, 칼을 도끼로), 표정, 자세 | ART-EDIT |
| 새 캐릭터·배경, 분위기 전체 변경 | ART-NEW |
| 걷기·달리기 프레임 | dtn-walkframe-making 또는 ART-ANIM(포즈 가이드) |

**한도 아끼기:**
- 코드로 되는 일(색, 크기, 정렬, 외곽선, 키 제거, 반전, 이음매)은 ART-FIX로 한다.
- 시안은 2×2 한 장으로 받는다.
- 한 호출에 한 장만 만든다.
- 작은 흠은 다시 뽑지 않고 편집한다.
- 합격본은 다시 만들지 않는다.
- 이미지 호출은 `-Effort low`로 한다.

**`STATUS=IMG_LIMIT`:**
- 남은 작업을 `art/queue.md`에 적는다.
- "이미지 한도가 찼어요(리셋 ○시). 그동안 코드 처리랑 코딩을 진행할게요"라고 한 줄로 알린다.
- ART-FIX, 절차 생성, 코딩은 계속 진행한다.

**`STATUS=LIMIT`(Codex 전체 한도):** 생성은 멈추고, `art.py`와 절차 생성은 Claude Code로 직접 돌린다.

## 8. 인간
**A. 일러스트(마스터 스틸·초상·턴어라운드)**
- 마스터 스틸: 1024 정사각, 전신, `full body visible, feet included`.
  - OpenAI 가이드는 사람을 그릴 때 신체 프레이밍, 상대 크기, 시선, 물건과의 상호작용을 적으라고 한다.
  - 시안 3개 중 하나를 고르고 5절로 다듬는다.
- 초상(대화창): 마스터를 FIRST로 넣고 `bust portrait, same face, hair, costume colours`. 얼굴 고정 항목(눈 모양, 흉터, 머리 색)을 keep에 적는다.
- 턴어라운드(정면·측면·뒤): 한 장에 1×3으로 만든다. 같은 키, 같은 발선. 애니메이션 참고용이다.
- 추천: 픽셀 게임이라도 마스터는 게임 크기(예: 64px 몸)로 축소했을 때 읽히는지 `fix`로 줄여서 먼저 본다.

**B. 애니메이션**
- 6절을 그대로 따른다. 기본 세트와 칸 수:
  - idle: 2×2
  - walk: 2×4
  - run: 2×4
  - jump: 1×4 (준비, 상승, 정점, 낙하)
  - land: 1×3
  - attack: 2×3 (준비, 예비동작, 타격, 이어짐, 회복, 대기)
  - hurt: 2×2
  - death: 4×4
- 무기를 든 손: 무기는 따로 그리고(11절) 손 소켓에 붙인다. 몸 시트에는 빈손이나 손잡이만 그린다.

## 9. 몬스터
**A. 일러스트**
- 실루엣을 먼저 정한다. 2×2 시안을 `pure black silhouettes only`로 받아 읽히는 모양을 고른 다음 칠한 마스터를 만든다.
- 해부 구조를 글로 고정한다: 다리 수, 꼬리, 날개, 머리 위치, 무기나 기관. `exactly 4 legs, 1 tail`처럼 숫자로 적는다.
- 층·등급 변형은 같은 마스터를 FIRST로 넣고 `THE ONLY CHANGE: palette shift to ... + add ...`로 만든다(던전 층마다 색 변화에 맞춤).

**B. 애니메이션**
- 이동 방식부터 적는다: grounded stride, quadruped, crawl, slither, hover bob, hop.
- 네발 보행: 앞다리와 뒷다리가 대각선끼리 짝을 지어 움직인다(trot). NEAR-앞+FAR-뒤가 함께, 그다음 FAR-앞+NEAR-뒤가 함께. 칸마다 그렇게 적는다.
- 기어가기·미끄러지기: 몸 전체가 파도처럼 움직인다. 머리에서 꼬리로 위상이 늦어진다.
- 공중 부유: 몸 상하 2~3px, 날개는 아래로 칠 때 빠르게, 올릴 때 느리게.
- 큰 몬스터·보스: 발과 골반을 고정하고, 몸통 압축·코어 맥동·장식이 한 박자 늦게 따라오는 것으로 움직인다. 몸 전체가 옆으로 미끄러지는 것을 금지한다.
- 공격 예고: 플레이어가 읽을 수 있게 예비동작 프레임을 길게 둔다.
  - sprite-forge의 애니메이션 계획 문서는 적의 공격 예고를 최소 28틱으로 잡는다.
  - 예고에는 색 번쩍임 같은 이펙트를 따로 붙인다(11절 이펙트).
- 사람형 몬스터(해골 등)는 8절 B와 6절을 그대로 쓴다. 뼈만 있으면 팔다리가 더 헷갈리므로 FAR 뼈를 반드시 어둡게 칠한다.

## 10. 배경
**A. 일러스트**
- **레이어로 나눠서 만든다:** 원경(하늘·먼 산), 중경, 근경, 전경 장식. 레이어마다 따로 생성하고 키 색 배경으로 받는다. 원경만 불투명이어도 된다.
- **카메라:** 횡스크롤은 `orthographic side elevation, flat horizon at 60% height, no vanishing point, no tilted perspective`. 탑다운은 `three-quarter top-down, fixed angle`으로 고정하고 모든 타일에 같은 각을 적는다.
- **가로 반복:** 생성은 넓게(예: 1536×1024) 하고, `seam`으로 좌우 이음매를 맞춘 뒤 `tile`로 3×3 반복을 확인한다.
- **타일셋:** `16 tiles in a 4x4 grid, each exactly N px, flat lighting from top-left, edges designed to connect`. 받은 뒤 `fix`로 격자를 자르고 팔레트를 맞추고, `tile`로 이음매를 검사한다.
- **층별 분위기:** 깊어질수록 뜨겁고 위험하게. 팔레트 카드를 층마다 따로 두고, 같은 구조 프롬프트에 팔레트와 소품만 바꾼다.
- **조명 맞추기:** 캐릭터와 같은 광원(왼쪽 위). 배경은 채도를 1~2단계 낮춰서 캐릭터가 떠 보이게 한다.

**B. 애니메이션**
- 움직이는 건 루프 요소만: 횃불, 용암, 물, 반짝임, 흔들리는 풀. 2×2~1×4, `starts and ends identical, camera locked`.
- 카메라 이동, 시차(패럴랙스), 화면 전환은 생성하지 않는다. 레이어 속도 차이로 엔진에서 만든다. AI로 장면 전환 그림을 만들면 원근이 무너진다.

## 11. 도구 (무기·아이템·소품·이펙트)
**A. 일러스트**
- **아이콘·아이템:** 4×4 시트 한 장에 16개, `each icon centred in its cell, same scale, same outline weight, same light`. 받은 뒤 `fix`로 격자 자르기와 팔레트 맞추기를 한다. 시트로 만들면 한도와 일관성 양쪽에 유리하다.
- **무기(손에 드는 것):**
  - 축을 고정한다: `grip at bottom-left, blade pointing to the top-right at 45°, centred`.
  - manifest에 손잡이 점(소켓 피벗)과 끝점을 기록한다. 그래야 모든 자세에서 손 소켓 각도로 돌려 붙일 수 있다.
- **소품(상자, 문, 제단):** 배경과 같은 카메라와 광원으로 만들고 발선(바닥 접점)을 지정한다.

**B. 애니메이션**
- 이펙트(타격, 폭발, 마법): 2×2, 점화 → 확장 → 정점 → 소멸. 몸과 분리해서 따로 만들고 엔진에서 겹친다.
- 투사체: 2×2 또는 1×4, 같은 모양에 작은 맥동만, 진행 방향 고정.
- 소품 동작(상자 열림, 문): 1×3~1×4, 바닥 접점 고정.
- 무기 휘두름 궤적(슬래시)은 이펙트로 따로 만든다. 무기 그림 자체는 회전으로 처리한다.

## 12. 세션과 내부 프로그램
- **레인:** 에셋마다 `art-<asset>` 레인 하나를 쓴다. 생성, 수정, 후처리를 같은 세션에서 이어 하므로 매번 스펙을 다시 설명하지 않는다.
- **내부 프로그램:** Codex는 프로젝트 폴더에서 workspace-write로 돌기 때문에, 같은 세션 안에서 다음을 바로 쓸 수 있다.
  - Python과 Pillow
  - ImageMagick, Aseprite CLI(`aseprite -b`, 설치돼 있을 때)
  - Unity 임포트 설정 스크립트
- 실제로 써 본 도구는 `art/NOTES.md`에 기록한다.
- 에셋당 생성은 최대 3번이다. 그래도 안 되면 ART-FIX로 맞추거나 절차 생성으로 간다(manifest의 `sourceType: procedural`). 합격본만 `art/final`에 두고, 원본은 지우거나 덮어쓰지 않는다.

## 13. 사용자 보고 형식
```
🎨 skel_hero 걷기 v2 (포즈 가이드 방식 · 8프레임)
[검사 스트립 1장]
- 자동 검사: 반주기 다름 ✅ · 발 미끄러짐 없음 ✅ · 키 변동 0.04
- 봐 주세요: 3번 프레임 앞팔 위치
- 다음: 괜찮으면 final로 옮기고 달리기
```
- 비교본이나 스트립은 한 장만 보낸다(SendUserFile).
- 고칠 곳은 격자 좌표와 프레임 번호로 다시 짚는다.
