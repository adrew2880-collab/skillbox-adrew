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

# 훅이 stdin으로 주는 JSON에서 cwd를 읽는다 (없으면 지금 폴더)
$cwd = (Get-Location).Path
if ([Console]::IsInputRedirected) {
  $raw = [Console]::In.ReadToEnd()
  if ($raw) { $j = $raw | ConvertFrom-Json; if ($j.cwd) { $cwd = $j.cwd } }
}
@{ cwd = $cwd; at = (Get-Date -Format s) } | ConvertTo-Json | Set-Content (Join-Path $sb "current.json") -Encoding UTF8

# 새 버전이 있으면 받는다 (창이 꺼져 있을 때만 교체, 실패해도 기존 것으로 계속)
$verFile = Join-Path $bin "version.txt"
$have = if (Test-Path $verFile) { (Get-Content $verFile -Raw).Trim() } else { "" }
$latest = ""
try { $latest = (Invoke-RestMethod -Uri "https://api.github.com/repos/adrew2880-collab/skillbox-adrew/releases/latest" -TimeoutSec 5).tag_name } catch {}
$running = Get-Process -Name "skillbox-git-window" -ErrorAction SilentlyContinue
if ((-not (Test-Path $exe)) -or ($latest -and $latest -ne $have -and -not $running)) {
  $url = "https://github.com/adrew2880-collab/skillbox-adrew/releases/latest/download/skillbox-git-window.exe"
  $tmp = "$exe.download"
  Invoke-WebRequest -Uri $url -OutFile $tmp -UseBasicParsing
  if (Test-Path $tmp) { Move-Item -Force $tmp $exe; if ($latest) { Set-Content $verFile $latest } }
  if (-not (Test-Path $exe)) { Write-Output "skillbox git 창을 받지 못했어요 → 인터넷 확인 후 /git"; exit 0 }
}

$args2 = @(); if ($Save) { $args2 += "--save" }
Start-Process -FilePath $exe -ArgumentList $args2 -WindowStyle Normal
exit 0
