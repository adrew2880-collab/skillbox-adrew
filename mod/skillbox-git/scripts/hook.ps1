# adrew-project: 메시지를 보낼 때, 가계도에 연결된 세션이면 직계 md를 대화에 넣는다
# 바뀐 게 없으면 아무것도 넣지 않는다 (같은 내용을 다시 넣지 않아 토큰을 아낌)
# skillbox-git 플러그인 UserPromptSubmit 훅이 부른다
$ErrorActionPreference = "SilentlyContinue"
$sb  = Join-Path $env:USERPROFILE ".skillbox"
$bin = Join-Path $sb "bin"
$exe = Join-Path $bin "skillbox-git-window.exe"
# 스킬이 없으면 바로 끝 (다른 사람은 아무 영향 없음)
if (-not (Test-Path (Join-Path $env:USERPROFILE ".claude\skills\adrew-project\SKILL.md"))) { exit 0 }
if (-not (Test-Path $exe)) { exit 0 }
# 옛 창(0.2.0 전)은 --hook을 몰라서 창이 뜨므로 부르지 않는다
$vf = Join-Path $bin "version.txt"
$ver = if (Test-Path $vf) { (Get-Content $vf -Raw).Trim() -replace '^window-v', '' } else { "" }
$ok = $false; try { $ok = ([version]$ver -ge [version]'0.2.0') } catch {}
if (-not $ok) { exit 0 }
$raw = ""; if ([Console]::IsInputRedirected) { $raw = (New-Object IO.StreamReader([Console]::OpenStandardInput(), (New-Object Text.UTF8Encoding $false))).ReadToEnd() }
if ($raw -notmatch '"session_id"\s*:\s*"([^"]+)"') { exit 0 }
$sid = $Matches[1]
New-Item -ItemType Directory -Force (Join-Path $sb "cache") | Out-Null
$out = Join-Path $sb ("cache\hook-" + $PID + ".txt")
Start-Process -FilePath $exe -ArgumentList @('--hook', 'prompt', $sid) -NoNewWindow -Wait -RedirectStandardOutput $out
if (Test-Path $out) { $o = Get-Content $out -Raw; Remove-Item $out -Force; if ($o) { [Console]::Out.Write($o) } }
exit 0
