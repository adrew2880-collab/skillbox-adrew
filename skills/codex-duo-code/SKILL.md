---
name: "codex-duo-code"
description: "클로드-코덱스 코딩: Claude가 설계·리뷰·보고만 하고 실제 코딩·빌드·테스트는 Codex CLI가 하게 해서 Claude 토큰을 줄일 때 사용 (Unity·깃허브 연동 포함)."
---

# 클로드-코덱스 코딩 (Claude = 머리, Codex = 몸)

- 사용자와의 대화, 수정 요청, 설계, 리뷰, 보고는 전부 Claude가 맡는다.
- 코드 작성, 수정, 빌드, 테스트, 파일 조작은 전부 Codex가 맡는다.
- 목표는 Claude 토큰을 최소로 쓰는 것이다. Claude가 직접 코드를 치는 건 Codex 한도가 다 찼을 때(8절)나 한두 줄짜리 긴급 수정일 때뿐이다.
- 같은 계정(같은 이메일)의 Claude와 Codex(ChatGPT 구독)를 쓴다. API 키는 쓰지 않는다.
- 그림 작업은 `codex-duo-art` 스킬을 쓴다. 같은 `tools/cc.ps1`과 AGENTS.md를 공유한다.

참고한 공개 스킬: amElnagdy/delegate-skills(codex-delegate: 세션 이어쓰기, 결과 계약), b1rd33/codex-skill(effort 프리셋), skills-directory/skill-codex(stderr 버리기).

## 0. 실행 위치와 금지 사항
- **실행 위치:** Codex는 사용자 Windows PC에서만 돈다. 다음 중 하나로 실행한다.
  - 이 채팅에 PC가 연결되어 있으면 device_bash
  - 사용자 PC의 Claude Code라면 Bash 도구
  - 명령은 어디서나 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\cc.ps1 ...` 한 줄이다.
- **작업 폴더:** `D:\GameProjects\<프로젝트>`. 캐시는 `D:\DevData`에 둔다. C드라이브로 조용히 바꾸지 않는다.
- **금지:**
  - `OPENAI_API_KEY`·`ANTHROPIC_API_KEY` 설정
  - `~/.codex/auth.json` 읽기
  - 사용자 확인 없는 `git push`, PR 생성, 공개 배포
- **정직:** 실행하지 않은 빌드나 테스트를 통과했다고 쓰지 않는다. Codex의 자기 보고는 믿지 않고 상태줄과 빌드 요약 파일로 확인한다.
- **처음 쓸 때:** `codex --version`, `codex login status`, `codex exec --help`로 아래 플래그(`--json`, `-o`, `resume`, `-i`)가 있는지 한 번 확인한다. 다르면 cc.ps1만 고친다.

## 1. 핵심 구조: 명령 세트로 짧게 지시하기
- **AGENTS.md가 긴 행동지침 전체를 담는다.** Codex는 매번 AGENTS.md를 자동으로 읽는다.
- 그래서 Claude는 매번 지침을 쓰지 않는다. `SET FEAT C03 적 추격 AI`처럼 **세트 이름과 한 줄 인자만** 보낸다.
- **세션 이어쓰기:** 레인(lane)마다 Codex 세션 ID를 `.cc\sessions\<lane>.txt`에 저장한다. 다음 지시는 `codex exec resume <ID>`로 바뀐 부분만 보낸다. 같은 설명을 다시 하지 않는다.
  - 레인: `main`(구현), `review`(읽기 전용 독립 리뷰), `art-<에셋>`(그림)
- **Claude가 읽는 것은 두 가지뿐이다.**
  - cc.ps1의 상태줄 한 줄
  - 12줄 이내로 제한된 보고서(`.cc\runs\*.md`)
  - jsonl 로그와 stderr는 FAIL일 때만 `-Tail 20`으로 본다.

## 2. 초기 구성 (프로젝트당 한 번, 이후 모든 세트가 빨라짐)
1. git 저장소가 없으면 `git init`을 하고 Unity용 `.gitignore`를 만든다. 원격 연결은 사용자가 원할 때만 한다(GitHub 계정: 사용자 메모 참고).
2. Claude가 `tools\cc.ps1`(아래 3절)과 `AGENTS.md`(아래 4절 템플릿)를 쓴다. 프로젝트 정보 칸만 채운다. Claude가 큰 글을 쓰는 건 이때 한 번뿐이다.
3. `cc.ps1 -Set INIT -New`를 실행한다. 이후는 Codex가 한다.
   - Unity 경로를 찾고 `tools\unity.ps1`(BUILD/TEST용)을 만든다.
   - `PROGRESS.md`를 만든다.
   - BUILD를 한 번 실제로 돌려 확인한다.
4. 상태줄이 OK이고 `.cc\build_errors.txt`가 비어 있으면 준비가 끝난 것이다.

## 3. tools/cc.ps1 (Codex 실행 래퍼)
```powershell
param([Parameter(Mandatory)][string]$Set, [string]$Arg = "", [string]$Brief = "",
  [string]$Lane = "main", [switch]$New, [string[]]$Image = @(),
  [ValidateSet("low","medium","high","xhigh")][string]$Effort = "medium",
  [switch]$ReadOnly, [switch]$FullAccess)
$ErrorActionPreference = "Continue"
$utf8 = New-Object System.Text.UTF8Encoding $false
$OutputEncoding = $utf8; [Console]::InputEncoding = $utf8; [Console]::OutputEncoding = $utf8
$root = Split-Path -Parent $PSScriptRoot; Set-Location $root
if ($env:OPENAI_API_KEY) { "STATUS=STOP REASON=OPENAI_API_KEY"; exit 3 }
$codex = (Get-Command codex -ErrorAction SilentlyContinue).Source
if (-not $codex) { $codex = "D:\DevData\ai-cli\node_modules\.bin\codex.cmd" }
if (-not (Test-Path $codex)) { "STATUS=STOP REASON=NO_CODEX"; exit 127 }
New-Item -ItemType Directory -Force ".cc\sessions", ".cc\runs" | Out-Null
$run = ".cc\runs\" + (Get-Date -Format "MMdd_HHmmss") + "_$Set"; $sf = ".cc\sessions\$Lane.txt"
$sid = if (-not $New -and (Test-Path $sf)) { (Get-Content $sf -Raw).Trim() } else { "" }
$body = if ($Brief) { Get-Content $Brief -Raw -Encoding UTF8 } else { "" }
$img = if ($Image.Count) { "Images: " + ($Image -join ", ") + " (open them with your image viewer)" } else { "" }
$prompt = "SET $Set $Arg`nAGENTS.md의 Sets/$Set 와 Report 규칙을 따른다.`n$img`n$body"
$sb = if ($FullAccess) {"danger-full-access"} elseif ($ReadOnly) {"read-only"} else {"workspace-write"}
$opt = @("--json", "-o", "$run.md", "-c", "model_reasoning_effort=$Effort", "--skip-git-repo-check")
if ($sid) { $a = @("exec", "-s", $sb, "resume", $sid) + $opt + @("-") }
else { $a = @("exec", "-s", $sb, "-C", $root) + $opt; foreach ($i in $Image) { $a += @("-i", $i) }; $a += "-" }
$prompt | & $codex @a 2> "$run.err" | Out-File "$run.jsonl" -Encoding utf8
$code = $LASTEXITCODE
$j = Get-Content "$run.jsonl" -Raw -ErrorAction SilentlyContinue
$tid = [regex]::Match("$j", '"thread_id"\s*:\s*"([^"]+)"').Groups[1].Value
if ($tid) { Set-Content $sf $tid }
$errs = ((Get-Content "$run.err" -Tail 40 -ErrorAction SilentlyContinue) -join " ") + " " +
  ((Select-String -Path "$run.jsonl" -Pattern '"type"\s*:\s*"(error|turn\.failed)"' -ErrorAction SilentlyContinue | ForEach-Object Line) -join " ")
$st = "OK"
if ($errs -match "(?i)usage limit|rate limit|quota|429|too many requests") { $st = if ($errs -match "(?i)image") {"IMG_LIMIT"} else {"LIMIT"} }
elseif ($errs -match "(?i)not logged in|unauthorized|401") { $st = "LOGIN" }
elseif ($code -ne 0 -or -not (Test-Path "$run.md")) { $st = "FAIL" }
$d = git diff --shortstat 2>$null; if (-not $d) { $d = "no-diff" }
"STATUS=$st SET=$Set LANE=$Lane SID=$(if($tid){$tid.Substring(0,8)}) DIFF=[$("$d".Trim())] REPORT=$run.md"
```
- 실행 예: `powershell -NoProfile -ExecutionPolicy Bypass -File tools\cc.ps1 -Set FEAT -Arg "C03 적 추격 AI"`
- **effort 프리셋:**
  - `low`: 오타, 이름 바꾸기, BUILD만
  - `medium`: 보통 기능, 버그 (기본)
  - `high`: 구조 변경, 까다로운 버그
  - `xhigh`: 거의 안 씀
  - 낮을수록 Codex 한도도 덜 쓴다.
- **오래 걸리는 세트:** FEAT·QUEUE는 백그라운드로 돌린다(Claude Code는 `run_in_background`, device_bash는 timeout을 넉넉히). 끝날 때 한 번만 본다. 중간에 반복해서 확인하지 않는다.
- **샌드박스 오류:** Windows 샌드박스 오류(특히 Unity 빌드)가 나면 그 세트만 `-FullAccess`로 한 번 다시 돌리고 PROGRESS.md에 적는다.

## 4. AGENTS.md 템플릿 (Claude가 INIT 때 한 번 씀)
```markdown
# AGENTS.md — Codex 작업 규칙 (Claude가 총괄, 너는 구현 담당)
## Project
- 이름/장르: <...>   엔진: Unity 6.3 LTS   경로: D:\GameProjects\<...>
- 기획서: docs/<spec>.md (필요한 절만 읽는다)
- 구조: Assets/_Game/{Scripts,Prefabs,Scenes,Art}, 네임스페이스 <Game>
## Rules
- 지시된 범위만 고친다. 관련 없는 리팩터링·이름 변경 금지.
- git add/commit/push 금지(총괄이 리뷰 후 커밋). API 키 설정, ~/.codex/auth.json 읽기 금지.
- Unity: 새 에셋은 .meta와 함께. ProjectSettings/Packages는 지시가 있을 때만. 씬 파일은 꼭 필요할 때만.
- 기획서와 다르게 해야 하면 멋대로 하지 말고 Report의 ASK에 적는다.
- 끝내기 전에 BUILD를 실제로 돌린다(TEST가 있으면 TEST도).
- PROGRESS.md 맨 위 "현재" 3줄(한 일/다음/막힌 것)을 갱신한다.
## Sets
- INIT: Unity.exe 경로 탐지(C:\Program Files\Unity\Hub\Editor\6000.3*), tools/unity.ps1 생성(-Mode build|test), Unity .gitignore 확인, PROGRESS.md 생성, BUILD 1회.
- FEAT <id> <내용>: handoffs/<id>.md가 있으면 그걸 따르고, 없으면 인자대로 구현 → BUILD → TEST → Report.
- FIX <내용|build>: "build"면 .cc/build_errors.txt의 오류부터 고친다. 원인을 찾아 고치고 BUILD로 확인.
- BUILD: tools/unity.ps1 -Mode build. 로그는 .cc/unity.log, 고유 "error CS" 줄 최대 20개를 .cc/build_errors.txt에(없으면 빈 파일).
- TEST: tools/unity.ps1 -Mode test (EditMode, 결과 .cc/tests.xml) → 통과/실패 수와 실패 이름만 보고.
- REVIEW <범위>: 파일 수정 금지. 버그(파일:줄, 입력→잘못된 결과), 기획서와 다른 점, 빠진 테스트를 심각한 순으로. 실행 확인과 추측을 구분.
- QUEUE <id들>: 각 id를 FEAT로 순서대로. 하나가 실패하면 거기서 멈추고 보고.
- REFACTOR <대상> <목표>: 동작은 바꾸지 않는다. BUILD·TEST 통과 필수.
## Report (마지막 메시지, 한국어, 12줄 이내, 코드 붙여넣기 금지)
STATUS: OK | PARTIAL | FAIL | REFUSED
DONE: 한 줄 요약
FILES: 바뀐 파일(최대 8개, 나머지는 +n)
BUILD: OK | 오류 N개 (상위 3개 파일:줄 메시지)
TEST: x/y 통과 | 안 돌림(이유)
ASK: 결정이 필요한 것 | 없음
```
- **tools/unity.ps1 핵심(INIT이 만든다):**
  - 빌드: `& $unity -batchmode -quit -nographics -projectPath . -logFile .cc\unity.log` 다음에 `Select-String .cc\unity.log "error CS\d+" | % Line | Sort -Unique | Select -First 20 > .cc\build_errors.txt`
  - 테스트: `-runTests -testPlatform EditMode -testResults .cc\tests.xml`. 이때는 `-quit`를 붙이지 않는다.
  - Unity 에디터가 같은 프로젝트를 열고 있으면 batchmode가 잠금으로 실패한다. BUILD 전에 사용자에게 에디터를 닫아 달라고 하거나, 에디터에서 확인하는 쪽을 택한다.

## 5. 작업 흐름 (매번)
1. **사용자 요청을 세트로 바꾼다.** 작은 것은 `-Arg` 한 줄로 충분하다. 큰 기능만 `handoffs\C<번호>.md`를 쓴다.
   - 내용: 목표 한 줄, 기획서 절 번호, 건드릴 파일, 완료 기준
   - 10줄 이내로 쓰고, 코드나 기획서 원문은 붙이지 않는다.
   - 작은 요청 여러 개는 handoff 여러 개 + `QUEUE` 한 번으로 묶는다. Claude가 확인하는 횟수가 줄어든다.
2. **실행한다:** `cc.ps1 -Set FEAT -Arg "C03"`. 같은 기능의 후속 수정은 `-New` 없이 실행해서 세션을 이어 간다.
3. **상태줄만 본다.**
   - `OK` → 4로
   - `FAIL` → `.err`·`.jsonl`을 `-Tail 20`만 본다
   - `LIMIT`·`LOGIN` → 8절로
4. **리뷰한다. 여기서만 Claude가 판단한다.**
   - `.cc\build_errors.txt`가 비었는지, TEST 수치가 맞는지 확인한다. 의심되면 `cc.ps1 -Set BUILD -Effort low`로 다시 돌린다.
   - `git diff --stat`을 본다. 위험한 파일(공통 타입, 저장/로드, 전투 수치)만 `git diff -- <파일>`로 부분만 읽는다.
   - 전체 diff는 150줄 이하일 때만 읽는다.
   - 큰 기능은 `cc.ps1 -Set REVIEW -Arg "<범위>" -Lane review -ReadOnly`로 다른 세션에 독립 리뷰를 맡긴다. Claude는 그 보고서만 읽는다.
5. **고칠 게 있으면 직접 고치지 않는다.** 바뀐 부분만 다시 지시한다.
   - 예: `cc.ps1 -Set FIX -Arg "EnemyChase.cs: 벽 뒤에서도 추격함 → 시야 레이캐스트 추가"`
   - 같은 레인에서 이어 간다.
6. **통과하면 Claude가 커밋한다.** `git add -A; git commit -m "C03: 적 추격 AI"` (작업 브랜치 `cx/<id>` 권장).
   - push와 PR은 사용자가 "올려줘"라고 할 때만 한다.
7. **사용자에게 9절 형식으로 짧게 보고한다.**
- **세션 정리:** 한 레인이 길어지면(마일스톤이 끝났거나 Codex가 엉뚱한 것을 기억할 때) `-New`로 새로 시작한다. 이어갈 내용은 PROGRESS.md가 들고 있다.

## 6. Claude 토큰 절약 규칙
- 지시에 코드나 기획서 원문을 붙이지 않는다. `파일:줄`, 함수 이름, 기획서 절 번호로 가리킨다.
- 파일 전체를 읽지 않는다. `rg -n`이나 `Select-String -Context 3`으로 필요한 줄만 본다.
- Codex가 쓴 코드를 다시 설명하거나 요약하지 않는다. 상태줄과 보고서가 그 역할을 한다.
- 오류도 Claude가 직접 분석하기 전에 `FIX build`로 Codex에게 먼저 맡긴다. 같은 오류가 두 번 남으면 그때만 Claude가 해당 줄을 읽고 방향을 정한다.
- 사용자 답변은 짧게 한다. 과정 설명은 하지 않고 결과만 말한다.
- 진행 상태는 PROGRESS.md 맨 위 3줄만 읽어서 파악한다.

## 7. 깃허브 연동과 상황 보고
- **둘이 같은 저장소를 본다.** Codex는 작업 트리를 고치고, Claude는 git으로 본다(`git status -sb`, `git diff --stat`, `git log --oneline -5`).
- 원격 연결, push, PR(`gh pr create`)은 사용자가 확인한 뒤에만 한다. 이 과정은 Claude가 맡는다(Codex 샌드박스는 .git 쓰기가 불안정하다).
- "지금 어디까지 됐어?"에는 아래처럼 3줄로 답한다.
  ```
  📍 브랜치 cx/C03 · 커밋 안 된 변경 3개 · 원격보다 2커밋 앞섬
  ✅ 최근: C02 플레이어 대시, C01 이동
  ➡️ 다음: C03 적 추격 (빌드 통과, 리뷰 대기)
  ```

## 8. 한도와 로그인
- **`STATUS=LIMIT` (Codex 코딩 한도 소진):**
  1. 사용자에게 한 줄로 알린다. 오류 메시지에 리셋 시각이 있으면 함께 적는다.
     예: "코덱스 한도가 찼어요(리셋 ○시). 그동안 제가 직접 이어서 할게요."
  2. Claude가 같은 AGENTS.md 규칙으로 직접 코딩한다(Claude Code 모드).
  3. PROGRESS.md에 `[Claude 대행]`으로 적는다. 한도가 풀리면 다시 Codex로 돌아간다.
- **`STATUS=IMG_LIMIT`:** 그림 작업만 멈춘다. 코딩은 그대로 Codex로 진행한다(`codex-duo-art` 7절).
- **`STATUS=LOGIN`:** "PowerShell에서 `codex login`이 필요해요"라고만 알린다. 로그인은 사용자가 직접 한다.

## 9. 사용자 보고 형식 (한국어, 짧게)
```
✅ 적 추격 AI 완성 (빌드 OK · 테스트 12/12)
- 바뀐 것: EnemyChase.cs 외 2개
- 확인해 주세요: 플레이 모드에서 추격 속도 느낌
- 다음: 공격 패턴(C04)
```
- 실패하면 ❌로 바꾸고, 무엇이 막혔는지와 내가 다음에 할 일을 한 줄씩 적는다.
- 자동 빌드와 테스트로 확인한 것과 사람이 봐야 하는 것을 구분해서 쓴다.