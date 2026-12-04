# skillbox git 설치 (Windows)
# PowerShell 한 줄:
#   irm https://raw.githubusercontent.com/adrew2880-collab/skillbox-adrew/main/install.ps1 | iex
# 또는 Claude 앱 Code 탭에 한 문장:
#   PowerShell로 irm https://raw.githubusercontent.com/adrew2880-collab/skillbox-adrew/main/install.ps1 | iex 실행해서 skillbox 설치해줘
#
# 하는 일: Git·GitHub CLI 확인(없으면 설치) → 깃허브 로그인(창이 따로 열림) → skillbox-git 플러그인 설치 → 다음 할 일 안내
# 여러 번 실행해도 괜찮다 (이미 된 단계는 건너뜀).

$ErrorActionPreference = "Continue"
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false } catch {}

function Say([string]$m) { Write-Host $m }
function Has([string]$c) { [bool](Get-Command $c -ErrorAction SilentlyContinue) }
function Refresh-Path {
  $env:Path = [Environment]::GetEnvironmentVariable("Path", "Machine") + ";" + [Environment]::GetEnvironmentVariable("Path", "User")
  foreach ($d in @("$env:ProgramFiles\Git\cmd", "$env:ProgramFiles\GitHub CLI", "$env:LOCALAPPDATA\Microsoft\WinGet\Links")) {
    if ((Test-Path $d) -and ($env:Path -notlike "*$d*")) { $env:Path += ";$d" }
  }
}

function Install-Skillbox {
  Say ""
  Say "== skillbox git 설치 =="

  # 1) Git, GitHub CLI
  Refresh-Path
  $need = @()
  if (-not (Has "git")) { $need += "Git.Git" }
  if (-not (Has "gh")) { $need += "GitHub.cli" }
  if ($need.Count -gt 0) {
    if (-not (Has "winget")) {
      Say "⚠ winget이 없어서 자동 설치를 못 해요 → https://git-scm.com/download/win 과 https://cli.github.com 에서 설치한 뒤 다시 실행해 주세요"
      return
    }
    foreach ($p in $need) {
      Say "설치 중: $p (관리자 허용 창이 뜨면 '예')"
      winget install --id $p -e --silent --accept-package-agreements --accept-source-agreements | Out-Null
    }
    Refresh-Path
    if (-not (Has "git") -or -not (Has "gh")) {
      Say "⚠ 설치는 했는데 아직 잡히지 않아요 → PowerShell을 새로 열고 같은 명령을 한 번 더 실행해 주세요"
      return
    }
  }
  Say "✓ Git, GitHub CLI 준비됨"

  # 2) 깃허브 로그인 (브라우저에서 코드 입력은 직접 해야 함)
  gh auth status *> $null
  if ($LASTEXITCODE -ne 0) {
    Say "깃허브 로그인이 필요해요. 새 PowerShell 창이 열리면 안내대로 로그인해 주세요 (브라우저에서 코드 입력). 최대 5분 기다려요."
    $cmd = 'gh auth login -h github.com -p https -w; gh auth setup-git; Write-Host ""; Write-Host "로그인 끝! 이 창은 닫아도 돼요"'
    Start-Process powershell -ArgumentList @("-NoExit", "-Command", $cmd)
    $waited = 0
    do {
      Start-Sleep -Seconds 5
      $waited += 5
      gh auth status *> $null
    } while ($LASTEXITCODE -ne 0 -and $waited -lt 300)
    if ($LASTEXITCODE -ne 0) {
      Say "⚠ 로그인을 확인하지 못했어요 → 로그인을 마친 뒤 같은 명령을 한 번 더 실행해 주세요"
      return
    }
  }
  gh auth setup-git *> $null
  $me = (gh api user -q .login 2>$null)
  Say "✓ 깃허브 로그인: $me"

  # 3) 플러그인 (느린 연결에 대비해 기다리는 시간을 늘림)
  $env:CLAUDE_CODE_PLUGIN_GIT_TIMEOUT_MS = "300000"
  $env:CLAUDE_CODE_PLUGIN_PREFER_HTTPS = "1"
  $claude = "$env:USERPROFILE\.local\bin\claude.exe"
  if (-not (Test-Path $claude)) {
    $cc = Get-Command claude -ErrorAction SilentlyContinue
    $claude = if ($cc) { $cc.Source } else { "" }
  }
  $ok = $false
  if ($claude) {
    Say "플러그인 설치 중 (1~3분)..."
    & $claude plugin marketplace add adrew2880-collab/skillbox-adrew *> $null
    & $claude plugin marketplace update adrew-codex-duo *> $null
    & $claude plugin install skillbox-git@adrew-codex-duo *> $null
    $list = (& $claude plugin list 2>&1 | Out-String)
    $ok = $list -match "skillbox-git"
  }
  if ($ok) {
    Say "✓ skillbox-git 플러그인 설치됨"
  } else {
    Say "⚠ 플러그인은 Claude 앱에서 마저 설치해 주세요: Code 탭에 아래 두 줄을 보내고, 물어보면 '허용'"
    Say "   /plugin marketplace add adrew2880-collab/skillbox-adrew"
    Say "   /plugin install skillbox-git@adrew-codex-duo"
  }

  # 4) 다음 할 일
  Say ""
  Say "== 거의 끝났어요 =="
  Say "1. Claude 앱을 완전히 껐다 켜고, Code 탭에서 아무 폴더로 세션을 열면 skillbox git 창이 떠요"
  Say "   (백신·'PC 보호' 창이 뜨면 검사가 끝날 때까지 기다리거나 '추가 정보 → 실행')"
  Say "2. 창 오른쪽 '사용할 스킬 → + 추가 → skillbox-adrew → adrew-project ⬇' → 가운데 칸 아래 '프로젝트 ▸'"
  if ($me) { Say "3. 팀장에게 깃허브 아이디를 알려 주세요: $me  (초대가 오면 창 맨 위에서 '수락')" }
  Say "업데이트는 창이 알아서 받아요."
}

Install-Skillbox
