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

# 창을 끄고 싶으면 ~/.skillbox/window-off 파일을 만든다
if (Test-Path (Join-Path $sb "window-off")) { exit 0 }

# 훅이 stdin으로 주는 JSON에서 cwd를 읽는다 (없으면 지금 폴더)
$cwd = (Get-Location).Path
if ([Console]::IsInputRedirected) {
  $raw = [Console]::In.ReadToEnd()
  if ($raw) { $j = $raw | ConvertFrom-Json; if ($j.cwd) { $cwd = $j.cwd } }
}
@{ cwd = $cwd; at = (Get-Date -Format s) } | ConvertTo-Json | Set-Content (Join-Path $sb "current.json") -Encoding UTF8

if (-not (Test-Path $exe)) {
  $url = "https://github.com/adrew2880-collab/skillbox-adrew/releases/latest/download/skillbox-git-window.exe"
  Invoke-WebRequest -Uri $url -OutFile $exe -UseBasicParsing
  if (-not (Test-Path $exe)) { Write-Output "skillbox git 창을 받지 못했어요 → 인터넷 확인 후 /git"; exit 0 }
}

$args2 = @(); if ($Save) { $args2 += "--save" }
Start-Process -FilePath $exe -ArgumentList $args2 -WindowStyle Normal
exit 0
