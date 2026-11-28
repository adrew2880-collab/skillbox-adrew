---
name: "codex-gpt-game-team"
description: "게임 제작에서 GPT Pro 구글 계정 연동(드라이브 기획서 가져오기)·Codex CLI 로그인·Codex 작업 위임/리뷰·Codex 이미지 생성(GPT 그래픽)을 쓸 때 사용."
---

# Claude + Codex(GPT) 게임 제작 팀 운영

Day to Night 횡스크롤판에서 쓰던 방식이다. Claude가 총괄을 맡고, Codex에게 코드 작업과 독립 리뷰, 그래픽 생성을 맡긴다. Codex는 ChatGPT 구독으로 돌리고 API 키는 쓰지 않는다.

## 0. 전제와 계정 (먼저 확인)
- **계정이 두 개다.**
  - Claude 계정의 구글 계정과 Codex/ChatGPT(GPT Pro) 계정의 구글 계정이 서로 다르다.
  - GPT Pro 계정에는 Claude가 없다.
- **기획서 위치:** GPT Pro 계정의 구글 드라이브에 있다. Day to Night의 경우 `Day_to_Night_Codex_2D_Reboot_2026-10-03` 폴더의 `DTN_Sideview_Complete_Spec.txt`와 `DTN_Codex_Start_Prompt.txt`이다.
- **작업 폴더:** 사용자 PC `D:\GameProjects\<프로젝트>`. C드라이브는 공간이 부족하다. 설치·캐시·브라우저는 `D:\DevData`에 두고, 실패해도 C로 조용히 바꾸지 않는다.
- **금지:**
  - `OPENAI_API_KEY`·`ANTHROPIC_API_KEY` 설정(유료 API로 청구될 수 있다)
  - git commit·push, 공개 배포, 유료 결제
  - `~/.codex/auth.json` 읽기
- **Windows 주의:**
  - 스마트 앱 컨트롤이 내려받은 `.bat`을 막는다. `.bat` 대신 PowerShell 명령을 직접 실행하도록 안내한다.
  - PowerShell 5.1에서는 스크립트 맨 위에 `$ErrorActionPreference = "Continue"`를 둔다. 그래야 네이티브 명령의 stderr가 오류로 처리되지 않는다.
- **실행 위치:**
  - Codex 로그인과 실행은 사용자 PC에서만 된다. PC와 연결된 장치 셸이 있으면 거기서 실행한다.
  - 클라우드 컨테이너에는 Codex 로그인이 없으므로, PC가 연결되지 않았으면 Codex 단계는 건너뛴다. 건너뛴 사실은 PROGRESS.md에 적는다.
- **정직하게 보고:**
  - 실행하지 않은 스크립트, 보지 않은 화면을 확인했다고 쓰지 않는다.
  - Day to Night 때는 아래 `.ps1` 스크립트를 사용자 PC에서 실행해 보지 못했고, 그래픽은 결국 코드로 만든 절차 생성 아트로 대신했다. 처음 쓸 때는 실제로 돌려 보고 결과를 기록한다.

## 1. 구글 계정 연동: GPT Pro 드라이브에서 기획서 가져오기
다음 중 되는 방법을 쓴다.
1. **브라우저 칸에서 로그인:**
   - 내장 브라우저(또는 Claude in Chrome)로 drive.google.com을 연다.
   - 사용자에게 GPT Pro 구글 계정으로 직접 로그인해 달라고 한다. Claude는 비밀번호를 입력하지 않는다.
   - 파일 미리보기 페이지의 텍스트를 읽어 `docs/`에 저장한다.
   - 긴 txt는 여러 번 나눠 읽고, 줄 수와 원본 대조(다른 사본이 있으면 해시나 차이 줄 수)로 확인한다.
2. **공유:** 사용자가 그 파일을 Claude 쪽 구글 계정에 공유하면, Google Drive 커넥터로 읽는다.
3. **업로드:** 사용자가 파일을 대화에 첨부하거나 작업 폴더에 넣는다.
- 로그인과 권한 부여는 사용자가 해야 하는 일이다. 이 단계에서만 멈추고 요청한다.

## 2. Codex CLI 설치와 로그인 (한 번만, 사용자 PC)
`scripts/setup-ai.ps1`이 하는 일:
1. `D:\DevData\ai-cli`, `D:\DevData\npm-cache`, `D:\DevData\ms-playwright` 폴더를 만든다.
2. Node 22 이상인지 확인한다.
3. `npm install --prefix D:\DevData\ai-cli @openai/codex@latest @anthropic-ai/claude-code@latest`로 CLI를 설치한다.
4. `codex login status`에 ChatGPT가 없으면 `codex login`을 실행한다. 브라우저에서 **Sign in with ChatGPT**를 누르고 GPT Pro 계정으로 로그인한다.
5. `codex features list`에서 image 기능이 있는지 확인한다.

공통 도우미 `tools/_cli.ps1`:
```powershell
$AiCliDir = "D:\DevData\ai-cli"; $ProjectRoot = Split-Path -Parent $PSScriptRoot
function Get-Cli([string]$Name) { $l = Join-Path $AiCliDir "node_modules\.bin\$Name.cmd"; if (Test-Path $l) { return $l }; $c = Get-Command $Name -ErrorAction SilentlyContinue; if ($c) { return $c.Source }; throw "$Name 없음. setup-ai.ps1 먼저" }
function Assert-NoApiKey { if ($env:OPENAI_API_KEY) { throw "OPENAI_API_KEY 설정됨 → 유료 API 청구 위험, 중단" } }
$env:npm_config_cache = "D:\DevData\npm-cache"; $env:PLAYWRIGHT_BROWSERS_PATH = "D:\DevData\ms-playwright"
```

## 3. 팀 구성과 파일 소유권
- **역할:**
  - 총괄: Claude 메인 세션
  - 전투·이동 코드: Codex (`tools/codex-task.ps1`)
  - 월드·경제, 아트·UI·오디오, 검증: Claude 서브에이전트
  - 그림: Codex 이미지 생성 (`tools/gpt-image.ps1`)
  - 단계마다 독립 리뷰: Codex (`tools/codex-review.ps1`)
- **소유권:** `AGENTS.md`에 담당별 소유 파일 표를 두고, 같은 파일을 두 담당이 동시에 고치지 않는다. 공통 타입·package.json·lockfile은 총괄만 고친다.
- **교차 검토:** Codex가 만든 코드는 Claude가 검증하고, Claude가 만든 코드는 Codex가 리뷰한다.
- **Claude 프로젝트 설정:**
  - 원격 도구는 `.claude`에 쓸 수 없다. 그래서 `claude-setup/` 폴더로 만들고, 설치 스크립트가 `.claude`로 이름을 바꾼다.
  - `settings.json`: env에 D드라이브 캐시를 넣는다. `allow`에 npm·npx·node·`powershell -NoProfile -ExecutionPolicy Bypass -File tools/:*`를, `deny`에 `git commit`·`git push`·`Read(~/.codex/auth.json)`를 넣는다. `defaultMode`는 `acceptEdits`.
- **시작:** `claude --permission-mode acceptEdits "docs/TEAM_KICKOFF.md를 읽고 진행. 이미 진행된 작업이 있으면 PROGRESS.md 다음 작업부터"`

## 4. Codex에게 작업 맡기기
> 새 프로젝트는 `codex-duo-code` 스킬(명령 세트 + 세션 이어쓰기 + 토큰 절약)을 우선 쓴다. 아래는 Day to Night 때의 원래 방식이다.

1. **작업 지시 파일 `handoffs/C<번호>_<이름>.md`를 쓴다.** 다음을 넣는다.
   - 목표 한 줄
   - 읽을 기획서 절 번호(원문을 붙여 넣지 않는다)
   - 소유 파일 목록과 사용할 공통 타입·이벤트, 입출력
   - 완료 기준과 테스트 명령
2. **백그라운드로 실행하고, 기다리는 동안 다른 작업을 한다.**
   ```
   powershell -NoProfile -ExecutionPolicy Bypass -File tools/codex-task.ps1 -Handoff handoffs/C01_xxx.md
   ```
   - 내부 명령: `$null | & $codex exec --skip-git-repo-check -s workspace-write -C <프로젝트> --output-last-message handoffs/<id>_codex_last.txt "<지시>" *> logs/codex/<id>_<시각>.log`
   - 지시문에는 다음을 넣는다: AGENTS.md를 따를 것, 소유 파일만 수정할 것, 테스트를 실제로 실행할 것, `handoffs/<id>_report.md`에 변경 파일·실행 명령·실제 검증·미검증·변경 요청을 한국어로 쓸 것.
3. **실패하면:**
   - Windows 샌드박스 오류: 한 번만 `-FullAccess`(`-s danger-full-access`)로 다시 돌리고 기록한다.
   - 로그인 오류: 멈추고 사용자에게 "PowerShell에서 codex login이 필요함"이라고만 알린다.
   - 한도 초과: PROGRESS.md에 적고 Claude가 그 작업을 이어서 한다.
4. **결과 받기:**
   - 보고서가 없으면 완료로 치지 않는다.
   - 검증 담당이 변경 파일을 리뷰하고 테스트를 다시 돌린다.
   - 변경 요청은 총괄이 처리한다.

## 5. Codex 독립 리뷰 (읽기 전용)
```
powershell -NoProfile -ExecutionPolicy Bypass -File tools/codex-review.ps1 -Focus "<범위>"
```
- 내부 명령: `codex exec -s read-only ... --output-last-message docs/verification/codex_review_<시각>.md`
- 지시문: 파일을 수정하지 말 것. 기획서 관련 절과 실제 코드를 비교할 것. 다음 네 가지를 심각한 순서로 적을 것.
  1. 버그(입력·상황 → 잘못된 결과, 파일:줄)
  2. 기획서와 다른 점
  3. 빠진 요구사항
  4. 빠진 테스트
  실행해서 확인한 것과 코드만 보고 추측한 것을 구분할 것.
- 맞는 지적은 해당 담당에게 수정 작업으로 넘기고, 틀린 지적은 이유를 적고 넘긴다.

## 6. GPT 그래픽 생성 (Codex 이미지 생성)
> 강화판은 `codex-duo-art` 스킬이다(정밀 수정 표시본, 시안 2×2, 코드 후처리, 세션 이어쓰기, 한도·정책 대응). 새 작업은 그쪽을 쓴다. 아래는 원래 방식이다.

그림이 필요하면 SVG나 단색 사각형으로 때우지 말고 이 단계를 먼저 쓴다.
1. **프롬프트를 만든다.** 기획서의 팔레트·크기·광원 절과 공통 프롬프트를 읽고, 에셋 ID·캔버스 크기·보이는 몸 크기·발 기준점을 채운 영어 문장으로 만든다. 큰따옴표는 쓰지 않는다.
2. **한 장씩 생성한다(1~2분).**
   ```
   powershell -NoProfile -ExecutionPolicy Bypass -File tools/gpt-image.ps1 -Prompt "<프롬프트>" -Name "<assetId>_v<번호>.png" [-Size 1024x1024]
   ```
   - 내부 동작: 임시 폴더 `temp/gpt-image/<시각>`에서 다음을 실행한다.
     `codex exec --skip-git-repo-check -s workspace-write -C <임시폴더> "Use your image_generation tool to create an image. PROMPT: <...>. Requirements: You MUST call the image_generation tool. Do NOT write a script, use curl, or fabricate a PNG any other way. Save the PNG as out.png in your current working directory. Reply with only the file name."`
   - `out.png`(없으면 가장 최근 png)를 `assets/source/gpt/<Name>`로 복사하고, `prompts.log`에 프롬프트를 기록한다.
   - 같은 이름이 있으면 덮어쓰지 않고 버전 번호를 올린다.
   - 아이디어 출처: github.com/oakplank/gpt-image-bridge
3. **검사한다.** 생성된 PNG를 직접 보고, 스크립트로 크기·알파·팔레트 근접도를 확인한다.
   - 생성 이미지는 스프라이트 격자, 발 위치, 투명 배경을 보장하지 않는다.
   - 그래서 프레임 정렬·축소·팔레트 양자화·손 소켓 지정은 `assets/work`에서 후처리한다.
4. **불합격이면** 프롬프트를 고쳐 다시 만든다(에셋당 최대 3번).
   - 그래도 안 되면 코드나 벡터 원본에서 픽셀 에셋을 직접 만든다. 예: `scripts/art-chars.ts`·`art-env.ts` 같은 절차 생성.
   - 이때 manifest의 sourceType에 `procedural`로 기록한다.
5. **최종 저장:** 합격한 PNG만 `assets/final`에 두고 manifest를 갱신한다. 원본은 지우거나 덮어쓰지 않는다.

## 7. 진행 기록과 재개
- **기록 파일:** `PROGRESS.md`(현재 단계·다음 작업·막힌 것), `DECISIONS.md`([B] 값과 이유), `TRACEABILITY.csv`.
- **사용 한도 대비:** 끊겨도 바로 이어갈 수 있게 자주 체크포인트한다.
  - 전체 zip과 소스 tar.gz base64를 만든다.
  - Claude 프로젝트 문서로 올린다. 프로젝트 용량이 꽉 차면 사용자에게 알린다.
- **보고:** 사용자에게는 한국어로 짧게 한다. 자동 테스트 / 브라우저 자동 확인 / 사람 확인을 구분해서 보고한다.