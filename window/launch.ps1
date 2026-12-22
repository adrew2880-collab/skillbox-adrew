# skillbox git 창 띄우기 (Claude Code SessionStart 훅과 /git 이 부른다)
# 1) 지금 작업 폴더를 ~/.skillbox/current.json 에 적는다
# 2) 창 실행 파일이 없으면 깃허브 릴리스에서 한 번 받는다
# 3) 창을 띄운다 (이미 떠 있으면 기존 창이 앞으로 나온다)
param([switch]$Save)
$ErrorActionPreference = "SilentlyContinue"
$sb  = Join-Path $env:USERPROFILE ".skillbox"
$bin = Join-Path $sb "bin"
$exe = Join-Path $bin "skillbox-git-window.exe"
New-Item -ItemType Directory -Force $sb, $bin | Out-Null

# /git 스킬이 늘 같은 경로로 부를 수 있게 이 파일을 ~/.skillbox/bin/launch.ps1 에도 둔다
$self = $MyInvocation.MyCommand.Path
$stable = Join-Path $bin "launch.ps1"
if ($self -and ($self -ne $stable)) { Copy-Item -Force $self $stable }

# 창을 끄고 싶으면 ~/.skillbox/window-off 파일을 만든다
if (Test-Path (Join-Path $sb "window-off")) { exit 0 }

# git·gh가 없으면 창이 비어 보이므로 미리 알려 준다 (훅 출력은 Claude Code 대화에 전달됨)
$need = @()
if (-not (Get-Command git -ErrorAction SilentlyContinue)) { $need += "Git" }
if (-not (Get-Command gh -ErrorAction SilentlyContinue)) { $need += "GitHub CLI" }
if ($need.Count) { Write-Output ("skillbox git: " + ($need -join ", ") + " 가 필요해요 → PowerShell에서 winget install Git.Git GitHub.cli 후 gh auth login") }

# 훅이 stdin으로 주는 JSON에서 cwd를 읽는다 (없으면 지금 폴더)
$cwd = (Get-Location).Path
$sid = ""
if ([Console]::IsInputRedirected) {
  $raw = (New-Object IO.StreamReader([Console]::OpenStandardInput(), (New-Object Text.UTF8Encoding $false))).ReadToEnd()  # UTF-8로 읽어야 한글 폴더 JSON이 안 깨짐
  if ($raw) { $j = $raw | ConvertFrom-Json; if ($j.cwd) { $cwd = $j.cwd }; if ($j.session_id) { $sid = [string]$j.session_id } }
}
# 폴더가 그대로면 다시 쓰지 않는다 (창은 이 파일이 바뀌면 다시 그려서, 자주 쓰면 깜빡인다)
$curFile = Join-Path $sb "current.json"
$old = ""; if (Test-Path $curFile) { try { $old = (Get-Content $curFile -Raw | ConvertFrom-Json).cwd } catch {} }
if ($old -ne $cwd) { @{ cwd = $cwd; at = (Get-Date -Format s) } | ConvertTo-Json | Set-Content $curFile -Encoding UTF8 }

# 새 버전이 있으면 받는다 (창이 꺼져 있을 때만 교체, 실패해도 기존 것으로 계속)
$verFile = Join-Path $bin "version.txt"
$have = if (Test-Path $verFile) { (Get-Content $verFile -Raw).Trim() } else { "" }
$latest = ""
try { $latest = (Invoke-RestMethod -Uri "https://api.github.com/repos/adrew2880-collab/skillbox-adrew/releases/latest" -TimeoutSec 5).tag_name } catch {}
$running = Get-Process -Name "skillbox-git-window" -ErrorAction SilentlyContinue
if ((-not (Test-Path $exe)) -or ($latest -and $latest -ne $have -and -not $running)) {
  $url = "https://github.com/adrew2880-collab/skillbox-adrew/releases/latest/download/skillbox-git-window.exe"
  $tmp = "$exe.download"
  Remove-Item -Force $tmp
  # curl이 훨씬 빠르다 (Windows 10부터 들어 있음). 끝까지 받았을 때만 바꾼다: 받다 만 파일로 덮어쓰지 않게
  $got = $false
  if (Get-Command curl.exe -ErrorAction SilentlyContinue) {
    curl.exe -fsSL --connect-timeout 8 --max-time 40 -o $tmp $url
    $got = ($LASTEXITCODE -eq 0)
  } else {
    $ProgressPreference = "SilentlyContinue"
    try { Invoke-WebRequest -Uri $url -OutFile $tmp -UseBasicParsing -TimeoutSec 40 -ErrorAction Stop; $got = $true } catch {}
  }
  if ($got -and (Test-Path $tmp) -and (Get-Item $tmp).Length -gt 1MB) { Move-Item -Force $tmp $exe; if ($latest) { Set-Content $verFile $latest } }
  if (-not (Test-Path $exe)) { Write-Output "skillbox git 창을 받지 못했어요 → 인터넷 확인 후 /git"; exit 0 }
}

# Claude Code는 훅이 끝나면 훅이 띄운 프로그램도 같이 닫는다.
# 그래서 Windows(WMI)에게 대신 실행을 맡겨 훅과 떨어진 프로세스로 띄운다.
$cmdline = '"' + $exe + '"'; if ($Save) { $cmdline += " --save" }
$started = $false
try {
  $r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = $cmdline; CurrentDirectory = $bin } -ErrorAction Stop
  if ($r.ReturnValue -eq 0) { $started = $true }
} catch {}
if (-not $started) {
  $args2 = @(); if ($Save) { $args2 += "--save" }
  Start-Process -FilePath $exe -ArgumentList $args2 -WindowStyle Normal
}

# adrew-project: 이 세션을 기록하고(창의 ‘내 세션’ 목록), md를 적용한 세션이면 고른 md를 대화에 넣는다.
# skillbox-git 플러그인 훅(scripts\launch.ps1)에서만, 창 0.2.0 이상일 때만 (옛 창은 --hook을 모른다)
$ver = if (Test-Path $verFile) { (Get-Content $verFile -Raw).Trim() -replace '^window-v', '' } else { "" }
$newExe = $false; try { $newExe = ([version]$ver -ge [version]'0.2.0') } catch {}
if ($sid -and $newExe -and ($self -like '*\scripts\launch.ps1') -and -not $need.Count) {
  $out = Join-Path $sb ("cache\hook-" + $PID + ".txt")
  New-Item -ItemType Directory -Force (Join-Path $sb "cache") | Out-Null
  $c = $cwd.TrimEnd('\'); if ($c -match ':$') { $c += '\.' }
  Start-Process -FilePath $exe -ArgumentList @('--hook', 'start', $sid, ('"' + $c + '"')) -NoNewWindow -Wait -RedirectStandardOutput $out
  if (Test-Path $out) { $o = Get-Content $out -Raw; Remove-Item $out -Force; if ($o) { [Console]::Out.Write($o) } }
}
exit 0
