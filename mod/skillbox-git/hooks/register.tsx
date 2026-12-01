import { atom, read, update } from 'claude-code'
import type { EngineInterface, Register, RenderChildren } from 'claude-code'

import type { Tab, Visibility } from '../types'

const PLUGIN = 'skillbox-git'
const PANE = 'skillbox-git'
const ACCOUNT = 'adrew2880-collab'
const REPO = 'skillbox-adrew'
const VERSION = '0.14.0'

const tab = atom({ plugin: 'skillbox-git', key: 'tab' } as const, 'team' as Tab, {
  shape: 'tab-1',
})
const on = atom(
  { plugin: 'skillbox-git', key: 'on' } as const,
  { git: true } as Record<string, boolean>,
  { shape: 'on-1' },
)
const installed = atom(
  { plugin: 'skillbox-git', key: 'installed' } as const,
  { git: true } as Record<string, boolean>,
  { shape: 'installed-1' },
)
const folded = atom(
  { plugin: 'skillbox-git', key: 'folded' } as const,
  {} as Record<string, boolean>,
  { shape: 'folded-1' },
)
const query = atom({ plugin: 'skillbox-git', key: 'query' } as const, '', {
  shape: 'query-1',
})
const draft = atom({ plugin: 'skillbox-git', key: 'draft' } as const, '', {
  shape: 'draft-1',
})
const visibility = atom(
  { plugin: 'skillbox-git', key: 'visibility' } as const,
  'private' as Visibility,
  { shape: 'visibility-1' },
)
const picked = atom(
  { plugin: 'skillbox-git', key: 'picked' } as const,
  {} as Record<string, string>,
  { shape: 'picked-1' },
)
// 설치 진행 중인 스킬 (다운로드 버튼 → "설치 중…")
const busy = atom(
  { plugin: 'skillbox-git', key: 'busy' } as const,
  {} as Record<string, boolean>,
  { shape: 'busy-1' },
)
// 설치 실패 시 그 자리 아래에 보여 줄 ⚠️ 한 줄
const failed = atom(
  { plugin: 'skillbox-git', key: 'failed' } as const,
  {} as Record<string, string>,
  { shape: 'failed-1' },
)

// ── 팀: 받은 초대, 새로고침(fetch) 결과, 초대 입력 ──
type Invite = { id: number; from: string; repo: string }
type FetchInfo = {
  at: string // 마지막 확인 HH:MM
  n: number // 새 커밋 수
  by: string // 마지막 커밋 작성자
  when: string // 마지막 커밋 HH:MM
  where: string // 가장 많이 바뀐 맨 위 폴더
  changed: string[] // 바뀐 파일 경로
  err: string
}
const invites = atom(
  { plugin: 'skillbox-git', key: 'invites' } as const,
  [] as Invite[],
  { shape: 'invites-1' },
)
const joined = atom(
  { plugin: 'skillbox-git', key: 'joined' } as const,
  [] as { from: string; repo: string }[],
  { shape: 'joined-1' },
)
const fetched = atom(
  { plugin: 'skillbox-git', key: 'fetched' } as const,
  { at: '', n: 0, by: '', when: '', where: '', changed: [], err: '' } as FetchInfo,
  { shape: 'fetched-1' },
)
const inviteDraft = atom({ plugin: 'skillbox-git', key: 'inviteDraft' } as const, '', {
  shape: 'inviteDraft-1',
})
const teamMsg = atom({ plugin: 'skillbox-git', key: 'teamMsg' } as const, '', {
  shape: 'teamMsg-1',
})

// ── 고정 패널(프롬프트 위 띠): 접기, 저장 탭, 결과 한 줄 ──
type SaveInfo = { name: string; email: string; origin: string; lastCommit: string; lastPush: string }
const collapsed = atom({ plugin: 'skillbox-git', key: 'collapsed' } as const, false, { shape: 'collapsed-1' })
const commitOpen = atom({ plugin: 'skillbox-git', key: 'commitOpen' } as const, false, { shape: 'commitOpen-1' })
const commitMsg = atom({ plugin: 'skillbox-git', key: 'commitMsg' } as const, '', { shape: 'commitMsg-1' })
const idEdit = atom({ plugin: 'skillbox-git', key: 'idEdit' } as const, false, { shape: 'idEdit-1' })
const nameDraft = atom({ plugin: 'skillbox-git', key: 'nameDraft' } as const, '', { shape: 'nameDraft-1' })
const emailDraft = atom({ plugin: 'skillbox-git', key: 'emailDraft' } as const, '', { shape: 'emailDraft-1' })
const saveInfo = atom(
  { plugin: 'skillbox-git', key: 'saveInfo' } as const,
  { name: '', email: '', origin: '', lastCommit: '', lastPush: '' } as SaveInfo,
  { shape: 'saveInfo-1' },
)
const result = atom({ plugin: 'skillbox-git', key: 'result' } as const, '', { shape: 'result-1' })
const made = atom(
  { plugin: 'skillbox-git', key: 'made' } as const,
  [] as { name: string; visibility: Visibility }[],
  { shape: 'made-1' },
)

// origin URL → "계정/저장소"
const repoOf = (url: string) => url.trim().replace(/\.git$/, '').replace(/^.*github\.com[/:]/, '')

const hhmm = (d: Date) =>
  `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`

// gh api user/repository_invitations 응답 → Invite[]
const parseInvites = (json: string): Invite[] => {
  const raw = JSON.parse(json) as {
    id: number
    inviter?: { login?: string }
    repository?: { full_name?: string }
  }[]
  return raw.map(r => ({
    id: r.id,
    from: r.inviter?.login ?? '?',
    repo: r.repository?.full_name ?? '?',
  }))
}

// git log HEAD..@{u} --format=%an%x09%at 와 git diff --name-only 결과 → FetchInfo
const summarizeFetch = (log: string, files: string, now: Date): FetchInfo => {
  const commits = log.split('\n').filter(Boolean).map(l => {
    const [by = '?', at = '0'] = l.split('\t')
    return { by, at: Number(at) }
  })
  const changed = files.split('\n').map(s => s.trim()).filter(Boolean)
  const count = new Map<string, number>()
  for (const f of changed) {
    const top = f.includes('/') ? (f.split('/')[0] ?? f) : '/'
    count.set(top, (count.get(top) ?? 0) + 1)
  }
  const where = [...count].sort((a, b) => b[1] - a[1])[0]?.[0] ?? ''
  const last = commits[0]
  return {
    at: hhmm(now),
    n: commits.length,
    by: last?.by ?? '',
    when: last ? hhmm(new Date(last.at * 1000)) : '',
    where,
    changed,
    err: '',
  }
}

// 초대는 깃허브 아이디로만: 이메일이면 안내 한 줄, 아이디 모양이 아니면 다른 한 줄
const checkInviteId = (v: string): string => {
  const s = v.trim()
  if (!s) return ''
  if (s.includes('@')) return '⚠️ 개인 저장소는 깃허브 아이디로만 초대돼요 → 친구 깃허브 아이디를 넣어주세요'
  if (!/^[A-Za-z0-9](?:[A-Za-z0-9]|-(?=[A-Za-z0-9])){0,38}$/.test(s))
    return '⚠️ 깃허브 아이디 모양이 아니에요 → 영문·숫자·하이픈(-)만, 39자까지'
  return ''
}

// Data from the skillbox-adrew repo (sources.json, presets/, skills/) at build time.
// The mod reads live data through the chat when a button sends a command.
const TEAM = [
  { title: '관리', members: [{ name: ACCOUNT, role: '관리자', path: '/ (전체)' }] },
]
const INFO: Record<string, string> = {
  git: '/git 명령·창',
  'codex-duo': '코덱스 모드',
  'codex-duo-code': '코덱스 코딩',
  'codex-duo-art': '코덱스 그림',
  'github-hub': '깃허브 연동·팀',
  'codex-gpt-game-team': '예전 게임팀 방식',
  'dtn-walkframe-making': '걷기 프레임',
  ponytail: '최소 코드 모드',
  'ponytail-review': '단순화 리뷰',
  'ponytail-audit': '저장소 점검',
  'ponytail-debt': '미룬 일 목록',
  'ponytail-gain': '절약 효과',
  'ponytail-help': '도움말',
}
const FOLDERS: { name: string; items: string[] }[] = [
  {
    name: REPO,
    items: [
      'git',
      'codex-duo',
      'codex-duo-code',
      'codex-duo-art',
      'github-hub',
      'codex-gpt-game-team',
      'dtn-walkframe-making',
    ],
  },
  {
    name: 'ponytail',
    items: [
      'ponytail',
      'ponytail-review',
      'ponytail-audit',
      'ponytail-debt',
      'ponytail-gain',
      'ponytail-help',
    ],
  },
]
const PRESETS: Record<string, string[]> = {
  '게임 개발 (코덱스)': [
    'codex-duo',
    'codex-duo-code',
    'codex-duo-art',
    'git',
    'github-hub',
    'dtn-walkframe-making',
  ],
}
const ENTRIES: { name: string; isDir: boolean }[] = [
  { name: 'skills', isDir: true },
  { name: 'presets', isDir: true },
  { name: 'mod', isDir: true },
  { name: 'zips', isDir: true },
  { name: '.claude-plugin', isDir: true },
  { name: 'README.md', isDir: false },
  { name: 'sources.json', isDir: false },
]
const REPOS: { name: string; visibility: Visibility; date: string }[] = [
  { name: REPO, visibility: 'public', date: '오늘' },
]
const GUIDE = [
  '다른 프로젝트·채팅에서 창 띄우기: /git',
  '창 닫기: "깃 창 닫기"',
  '깃허브 연동 계정 변경: /git account change',
  '깃허브 연동 재확인: /git account check',
]

// data.json이 바뀌면 올라가는 번호: 그리기가 이 값을 읽어서 다시 그려진다
const rev = atom({ plugin: 'skillbox-git', key: 'rev' } as const, 0, { shape: 'rev-1' })

// ~/.skillbox/cache/data.json: 위젯 DATA와 같은 모양. Claude가 쓰고 모드가 읽는다.
type Data = {
  account?: string
  team?: { t: string; m: { n: string; r: string; p: string }[] }[]
  repos?: (string | { n: string; v?: Visibility; d?: string })[]
  repo?: string
  files?: string[]
  info?: Record<string, string>
  folders?: { name: string; items: string[] }[]
  presets?: Record<string, string[]>
  installed?: Record<string, boolean | number>
  on?: Record<string, boolean | number>
  errors?: string[]
}
type View = {
  ACCOUNT: string
  REPO: string
  TEAM: typeof TEAM
  INFO: Record<string, string>
  FOLDERS: typeof FOLDERS
  PRESETS: Record<string, string[]>
  ENTRIES: typeof ENTRIES
  REPOS: typeof REPOS
  installed: Record<string, boolean>
  on: Record<string, boolean>
  errors: string[]
}
const DEFAULT_VIEW: View = {
  ACCOUNT, REPO, TEAM, INFO, FOLDERS, PRESETS, ENTRIES, REPOS,
  installed: {}, on: {}, errors: [],
}
const bools = (r?: Record<string, boolean | number>) =>
  Object.fromEntries(Object.entries(r ?? {}).map(([k, v]) => [k, !!v]))
const toView = (d: Data): View => {
  const repo = d.repo ?? REPO
  const tops = new Map<string, boolean>()
  for (const f of d.files ?? []) {
    const [head, ...rest] = f.split('/')
    if (head) tops.set(head, (tops.get(head) ?? false) || rest.length > 0)
  }
  return {
    ACCOUNT: d.account ?? ACCOUNT,
    REPO: repo,
    TEAM: d.team
      ? d.team.map(g => ({ title: g.t, members: g.m.map(m => ({ name: m.n, role: m.r, path: m.p })) }))
      : TEAM,
    INFO: { ...INFO, ...(d.info ?? {}) },
    FOLDERS: d.folders?.length ? d.folders.map(f => ({ name: f.name, items: f.items })) : FOLDERS,
    PRESETS: d.presets ?? PRESETS,
    ENTRIES: tops.size
      ? [...tops].map(([name, isDir]) => ({ name, isDir })).sort((a, b) => Number(b.isDir) - Number(a.isDir))
      : ENTRIES,
    REPOS: d.repos?.length
      ? d.repos.map(r =>
          typeof r === 'string'
            ? { name: r, visibility: 'private' as Visibility, date: '' }
            : { name: r.n, visibility: r.v ?? 'private', date: r.d ?? '' },
        )
      : REPOS,
    installed: bools(d.installed),
    on: bools(d.on),
    errors: d.errors ?? [],
  }
}
let cache: { mtime: number; view: View } | undefined
const homeOf = async ($: { env: { get: (n: string) => Promise<string | undefined> } }) =>
  (await $.env.get('USERPROFILE')) ?? (await $.env.get('HOME'))

// ── 팀 동작: gh·git을 모드가 직접 실행한다 (모델 턴 없이 바로) ──
const loadInvites = async ($: EngineInterface) => {
  const r = await $.process.run(['gh', 'api', 'user/repository_invitations'], { timeoutMs: 15000 })
  if (r.exitCode !== 0) {
    await update($, teamMsg, () => '⚠️ 초대 목록을 못 불러왔어요 → /git account check')
    return
  }
  await update($, invites, () => parseInvites(r.stdout || '[]'))
}
const answerInvite = async ($: EngineInterface, inv: Invite, accept: boolean) => {
  const r = await $.process.run(
    ['gh', 'api', '-X', accept ? 'PATCH' : 'DELETE', `user/repository_invitations/${inv.id}`],
    { timeoutMs: 15000 },
  )
  if (r.exitCode !== 0) {
    await update($, teamMsg, () => `⚠️ ${inv.repo} 초대 ${accept ? '수락' : '거절'} 실패 → 깃허브 알림에서 직접`)
    return
  }
  await update($, invites, l => l.filter(x => x.id !== inv.id))
  if (accept) {
    // 팀 목록·저장소 목록에 바로 넣는다
    await update($, joined, l => [...l.filter(x => x.repo !== inv.repo), { from: inv.from, repo: inv.repo }])
    await update($, teamMsg, () => `✅ ${inv.repo} 팀에 들어갔어요`)
  } else {
    await update($, teamMsg, () => `${inv.repo} 초대를 거절했어요`)
  }
}
const refreshRepo = async ($: EngineInterface) => {
  const now = new Date()
  const f = await $.process.run(['git', 'fetch', '--quiet'], { timeoutMs: 60000 })
  if (f.exitCode !== 0) {
    await update($, fetched, x => ({ ...x, at: hhmm(now), err: '⚠️ 새로고침 실패 → 이 폴더가 깃 저장소인지, 원격이 있는지 확인' }))
    return
  }
  const log = await $.process.run(['git', 'log', 'HEAD..@{u}', '--format=%an%x09%at'])
  const files = await $.process.run(['git', 'diff', '--name-only', 'HEAD...@{u}'])
  if (log.exitCode !== 0) {
    await update($, fetched, x => ({ ...x, at: hhmm(now), n: 0, changed: [], err: '⚠️ 따라가는 원격 브랜치가 없어요 → git push -u origin <브랜치>' }))
    return
  }
  await update($, fetched, () => summarizeFetch(log.stdout, files.stdout, now))
}
const pullRepo = async ($: EngineInterface) => {
  const r = await $.process.run(['git', 'pull', '--ff-only', '--quiet'], { timeoutMs: 120000 })
  if (r.exitCode !== 0) {
    await update($, fetched, x => ({ ...x, err: '⚠️ 받기 실패(내 변경과 겹침) → "깃 받기 도와줘"라고 보내 주세요' }))
    return
  }
  await refreshRepo($)
}

// ── 저장 탭 동작 ──
const git = ($: EngineInterface, args: string[], timeoutMs = 30000) =>
  $.process.run(['git', ...args], { timeoutMs })
const firstLine = (s: string) => s.trim().split('\n')[0] ?? ''
const say1 = ($: EngineInterface, line: string) => update($, result, () => line)

const loadSaveInfo = async ($: EngineInterface) => {
  const [n, m, o, c, p] = await Promise.all([
    git($, ['config', 'user.name']),
    git($, ['config', 'user.email']),
    git($, ['remote', 'get-url', 'origin']),
    git($, ['log', '-1', '--format=%cd', '--date=format:%m-%d %H:%M']),
    git($, ['log', '-1', '--format=%cd', '--date=format:%m-%d %H:%M', '@{u}']),
  ])
  await update($, saveInfo, () => ({
    name: n.stdout.trim(),
    email: m.stdout.trim(),
    origin: o.exitCode === 0 ? repoOf(o.stdout) : '',
    lastCommit: c.exitCode === 0 ? c.stdout.trim() : '',
    lastPush: p.exitCode === 0 ? p.stdout.trim() : '',
  }))
}
const doCommit = async ($: EngineInterface, message: string) => {
  const msg = message.trim() || '이 대화 진행 상황'
  const add = await git($, ['add', '-A'])
  if (add.exitCode !== 0) return say1($, `⚠️ ${firstLine(add.stderr)} → 이 폴더가 깃 저장소인지 확인`)
  const r = await git($, ['commit', '-m', msg])
  if (r.exitCode !== 0) {
    const out = r.stdout + r.stderr
    if (/nothing to commit|nothing added/i.test(out)) return say1($, '⚠️ 커밋할 변경이 없어요 → 파일을 고친 뒤 다시')
    if (/user\.name|user\.email|identity/i.test(out)) return say1($, '⚠️ 커밋 이름·이메일이 없어요 → 아래 이름·이메일을 넣어 주세요')
    return say1($, `⚠️ ${firstLine(r.stderr) || '커밋 실패'} → "깃 커밋 도와줘"라고 보내 주세요`)
  }
  await update($, commitOpen, () => false)
  await update($, commitMsg, () => '')
  await loadSaveInfo($)
  return say1($, `✓ 커밋 완료 ${hhmm(new Date())}`)
}
const doPush = async ($: EngineInterface, target: string) => {
  const info = await read($, saveInfo)
  // 고른 저장소가 origin과 다르면 그 저장소로, 같으면 origin으로
  const args =
    target && target !== info.origin
      ? ['push', `https://github.com/${target}.git`, 'HEAD']
      : ['push', '-u', 'origin', 'HEAD']
  const r = await git($, args, 120000)
  if (r.exitCode !== 0) {
    const out = r.stderr
    if (/rejected|fetch first|non-fast-forward/i.test(out)) return say1($, '⚠️ 원격에 새 커밋이 있어요 → 팀원·폴더 탭 ↻ 후 받기, 그다음 푸시')
    if (/No configured push destination|does not appear to be a git repository|origin/i.test(out) && !info.origin)
      return say1($, '⚠️ 푸시할 저장소가 없어요 → 저장소를 고르거나 저장소 추가')
    if (/Authentication|403|denied/i.test(out)) return say1($, '⚠️ 깃허브 권한이 없어요 → /git account check')
    return say1($, `⚠️ ${firstLine(out) || '푸시 실패'} → "깃 푸시 도와줘"라고 보내 주세요`)
  }
  await loadSaveInfo($)
  return say1($, `✓ 푸시 완료 ${hhmm(new Date())}`)
}
const setIdentity = async ($: EngineInterface, name: string, email: string) => {
  if (email && !/^[^@\s]+@[^@\s]+$/.test(email)) return say1($, '⚠️ 이메일 모양이 아니에요 → name@example.com 처럼')
  if (name) await git($, ['config', 'user.name', name.trim()])
  if (email) await git($, ['config', 'user.email', email.trim()])
  await update($, idEdit, () => false)
  await loadSaveInfo($)
  return say1($, `✓ 커밋 이름·이메일 저장 ${hhmm(new Date())}`)
}
const createRepo = async ($: EngineInterface, name: string, vis: Visibility) => {
  const n = name.trim()
  if (!/^[A-Za-z0-9._-]{1,100}$/.test(n)) return say1($, '⚠️ 저장소 이름은 영문·숫자·- _ . 만 → 다시 입력')
  const r = await $.process.run(['gh', 'repo', 'create', n, vis === 'public' ? '--public' : '--private'], { timeoutMs: 60000 })
  if (r.exitCode !== 0) {
    if (/already exists/i.test(r.stderr)) return say1($, `⚠️ ${n}은 이미 있어요 → 다른 이름`)
    return say1($, `⚠️ ${firstLine(r.stderr) || '저장소 만들기 실패'} → /git account check`)
  }
  const acct = (await $.process.run(['gh', 'api', 'user', '-q', '.login'])).stdout.trim()
  await update($, picked, p => ({ ...p, [vis]: n }))
  await update($, made, l => [...l.filter(x => x.name !== n), { name: n, visibility: vis }])
  await update($, draft, () => '')
  return say1($, `✓ ${acct}/${n} (${vis === 'public' ? '퍼블릭' : '프라이빗'}) 만들었어요 ${hhmm(new Date())}`)
}

// ── 폴더·스킬 받기: 모드가 git으로 직접 (채팅에 프롬프트를 보내지 않는다) ──
const ok1 = (r: { exitCode: number }) => r.exitCode === 0
// owner/repo의 path(폴더나 파일)를 작업 폴더의 ./<repo>/ 로 받는다. 받은 절대 경로를 돌려준다.
const fetchPath = async ($: EngineInterface, full: string, path: string): Promise<string> => {
  const info = await read($, saveInfo)
  if (info.origin === full) {
    // 작업 폴더가 바로 그 저장소: 최신으로 받기만
    await git($, ['pull', '--ff-only', '--quiet'], 120000)
    const top = (await git($, ['rev-parse', '--show-toplevel'])).stdout.trim()
    return `${top}/${path}`
  }
  const dest = full.split('/')[1] ?? full
  // cone 방식: clone --sparse는 맨 위 파일(README 등)을 받고, 폴더는 sparse-checkout add로 더한다
  if (!(await $.fs.exists(`${dest}/.git`))) {
    const c = await git($, ['clone', '--depth', '1', '--filter=blob:none', '--sparse', `https://github.com/${full}.git`, dest], 180000)
    if (!ok1(c)) throw new Error(firstLine(c.stderr) || 'clone 실패')
  }
  if (!(await $.fs.exists(`${dest}/${path}`))) {
    const a = await git($, ['-C', dest, 'sparse-checkout', 'add', path], 120000)
    if (!ok1(a)) throw new Error(firstLine(a.stderr) || '받기 실패')
  }
  const top = (await git($, ['-C', dest, 'rev-parse', '--show-toplevel'])).stdout.trim()
  if (!(await $.fs.exists(`${top}/${path}`))) throw new Error(`${path}이(가) 저장소에 없어요`)
  return `${top}/${path}`
}
const winPath = (p: string) => p.replace(/\//g, '\\')
const getEntry = async ($: EngineInterface, full: string, name: string) => {
  await say1($, `… ${name} 받는 중`)
  try {
    const at = await fetchPath($, full, name)
    return say1($, `✓ ${name} → ${winPath(at)}`)
  } catch (e) {
    return say1($, `⚠️ ${name} 받기 실패(${String((e as Error).message ?? e)}) → /git account check 후 다시`)
  }
}
// skillbox-adrew의 skills/<n>을 ~/.claude/skills/<n>으로 복사 (캐시 저장소에서 파일별로)
const SKILLS_REPO = 'adrew2880-collab/skillbox-adrew'
const installSkillFiles = async ($: EngineInterface, home: string, n: string): Promise<boolean> => {
  const cache = `${home}/.skillbox/cache/skillbox-adrew`
  if (!(await $.fs.exists(`${cache}/.git`))) {
    const c = await git($, ['clone', '--depth', '1', '--filter=blob:none', '--no-checkout', `https://github.com/${SKILLS_REPO}.git`, cache], 180000)
    if (!ok1(c)) return false
  } else {
    await git($, ['-C', cache, 'fetch', '--depth', '1', '--quiet', 'origin', 'HEAD'], 120000)
  }
  const ref = (await $.fs.exists(`${cache}/.git/FETCH_HEAD`)) ? 'FETCH_HEAD' : 'HEAD'
  const ls = await git($, ['-C', cache, 'ls-tree', '-r', '--name-only', ref, `skills/${n}/`], 60000)
  const files = ls.stdout.split('\n').map(s => s.trim()).filter(f => f && !/\.(zip|png|jpe?g|gif|webp|ico|pdf)$/i.test(f))
  if (!ok1(ls) || !files.some(f => f.endsWith('/SKILL.md'))) return false
  for (const f of files) {
    const show = await git($, ['-C', cache, 'show', `${ref}:${f}`], 60000)
    if (!ok1(show)) return false
    await $.fs.write(`${home}/.claude/skills/${f.slice('skills/'.length)}`, show.stdout)
  }
  return true
}

export const register: Register = on_ => {
  on_('session.start', async ($, e, next) => {
    // /git은 이 플러그인의 git 스킬(/skillbox-git:git)이 이미 쓴다. 같은 이름을 또 등록하면 엔진이 거절하고
    // 이 훅 전체가 멈춰 패널·표시 파일이 안 생겼다(v1.13~v1.17). 그래서 등록하지 않고 command.run에서 듣기만 한다.
    // 패널은 프롬프트 위 띠(AbovePrompt)에 고정된다: 대화를 스크롤해도 같은 자리
    void loadInvites($).catch(() => undefined)
    void loadSaveInfo($).catch(() => undefined)
    // 모드가 깔려 있다는 표시: git 스킬 0절이 이 파일로 /plugin 안내를 생략한다
    void (async () => {
      const home = await homeOf($)
      if (!home) return
      await $.fs.write(`${home}/.skillbox/mod`, `${PLUGIN} ${VERSION}\n`)
      // data.json이 바뀌면 탭을 다시 그린다 (Claude는 위젯 대신 이 파일만 쓴다)
      const path = `${home}/.skillbox/cache/data.json`
      let seen = -1
      $.clock.every(3000, () => {
        void (async () => {
          const m = (await $.fs.exists(path)) ? (await $.fs.stat(path)).mtimeMs : 0
          if (m !== seen) {
            seen = m
            await update($, rev, n => n + 1)
          }
        })().catch(() => undefined)
      })
    })().catch(() => undefined)

    return next(e)
  })

  // /git (스킬 쪽으로 가는 명령)을 들으면 패널을 펼치고, 스킬은 그대로 이어서 돈다. /git close는 접기만.
  on_('command.run', async ($, e, next) => {
    if (e.command !== 'git' && !e.command.endsWith(':git')) return next(e)
    const a = e.args.trim()
    if (a === 'close' || a === '닫기') {
      await update($, collapsed, () => true)
      return { text: '깃 패널을 접었어요. /git 으로 다시 펼쳐요.' }
    }
    await update($, collapsed, () => false)
    return next(e)
  })

  on_('ui.render', { component: 'AbovePrompt' }, async ($, e, next) => {
    if (e.props.hasSurvey) return next(e)
    const { Box, Text, Button, Input } = $.ui.resolve(e)
    await read($, rev)
    let D = DEFAULT_VIEW
    const home = await homeOf($)
    const dataPath = `${home ?? ''}/.skillbox/cache/data.json`
    if (home && (await $.fs.exists(dataPath))) {
      const st = await $.fs.stat(dataPath)
      if (!cache || cache.mtime !== st.mtimeMs) {
        try {
          cache = { mtime: st.mtimeMs, view: toView(JSON.parse(String(await $.fs.read(dataPath))) as Data) }
        } catch {
          cache = {
            mtime: st.mtimeMs,
            view: { ...DEFAULT_VIEW, errors: ['⚠️ data.json을 읽지 못했어요 → /git 으로 다시 만들기'] },
          }
        }
      }
      D = cache.view
    }
    const current = await read($, tab)
    const flags = { ...D.on, ...(await read($, on)) }
    const inst = { ...D.installed, ...(await read($, installed)) }
    const fold = await read($, folded)
    const q = await read($, query)
    const text = await read($, draft)
    const vis = await read($, visibility)
    const chosen = await read($, picked)
    const busyMap = await read($, busy)
    const failMap = await read($, failed)
    const invList = await read($, invites)
    const joinedList = await read($, joined)
    const fx = await read($, fetched)
    const invDraft = await read($, inviteDraft)
    const msg = await read($, teamMsg)
    const isCollapsed = await read($, collapsed)
    const cOpen = await read($, commitOpen)
    const cMsg = await read($, commitMsg)
    const editing = await read($, idEdit)
    const nDraft = await read($, nameDraft)
    const eDraft = await read($, emailDraft)
    const si = await read($, saveInfo)
    const res = await read($, result)
    const madeList = await read($, made)
    // 수락한 초대 저장소도 저장소 목록에 넣는다
    const repoList = [
      ...D.REPOS,
      ...joinedList
        .filter(j => !D.REPOS.some(r => r.name === (j.repo.split('/')[1] ?? j.repo)))
        .map(j => ({ name: j.repo.split('/')[1] ?? j.repo, visibility: 'private' as Visibility, date: '방금' })),
      ...madeList
        .filter(m => !D.REPOS.some(r => r.name === m.name))
        .map(m => ({ name: m.name, visibility: m.visibility, date: '방금' })),
    ]

    const say = (line: string) => () => $.prompt.submit({ text: line })
    const setTab = (t: Tab) => () => update($, tab, () => t)
    const toggleFold = (k: string) => () =>
      update($, folded, f => ({ ...f, [k]: !f[k] }))
    // 슬라이드 스위치 자리: 설치 안 된 스킬은 다운로드, 설치됐으면 켜기·끄기
    const toggleSkill = (n: string) => async () => {
      await update($, on, f => ({ ...f, [n]: !f[n] }))
      await say1($, `✓ ${n} ${flags[n] ? '끔' : '켬'} (적용을 누르면 이 프로젝트에 기록)`)
    }
    // 다운로드: "설치 중" 표시 → 설치 확인 후에만 설치됨·켜짐으로 바꾼다. 실패하면 원래대로 + ⚠️ 한 줄.
    const download = (n: string) => async () => {
      // 어떤 경우에도 먼저 "설치 중"을 그린다
      await update($, busy, f => ({ ...f, [n]: true }))
      await update($, failed, f => ({ ...f, [n]: '' }))
      try {
        // 설치 확인: ~/.claude/skills/<n>/SKILL.md 가 실제로 있는지 본다 (git 스킬 7절)
        const home = (await $.env.get('USERPROFILE')) ?? (await $.env.get('HOME'))
        if (!home) throw new Error('no home')
        const file = `${home}/.claude/skills/${n}/SKILL.md`
        let ok = await $.fs.exists(file)
        if (ok) {
          // 이미 있던 스킬도 "설치 중"을 잠깐 보여 준 뒤 켠다
          await $.clock.sleep(1200)
        } else if (FOLDERS[0]?.items.includes(n)) {
          // skillbox-adrew 스킬: 모드가 git으로 직접 받아 ~/.claude/skills/<n>에 쓴다
          ok = (await installSkillFiles($, home, n)) && (await $.fs.exists(file))
        } else {
          // 다른 저장소 스킬(ponytail 등)만 채팅에 부탁하고, 생길 때까지 최대 3분 확인
          await $.prompt.submit({ text: `${n} 스킬을 기본 스킬 저장소에서 ~/.claude/skills/${n}/ 에 설치해줘` })
          for (let i = 0; !ok && i < 60; i++) {
            await $.clock.sleep(3000)
            ok = await $.fs.exists(file)
          }
        }
        if (!ok) throw new Error('not installed')
        await update($, installed, f => ({ ...f, [n]: true }))
        await update($, on, f => ({ ...f, [n]: true }))
        await say1($, `✓ ${n} 설치 → ${winPath(file.replace(/\/SKILL\.md$/, ''))}`)
      } catch (err) {
        update($, failed, f => ({
          ...f,
          [n]: `⚠️ ${n} 설치 확인 안 됨 → 다시 누르거나 "${n} 스킬 설치해줘"라고 보내 주세요`,
        }))
        await say1($, `⚠️ ${n} 설치 실패 → 다시 누르기`)
      } finally {
        update($, busy, f => ({ ...f, [n]: false }))
      }
    }
    // 제거: 설치 기록과 켜짐을 지운다 (쓰레기통 버튼)
    const remove = (n: string) => async () => {
      await update($, installed, f => ({ ...f, [n]: false }))
      await update($, on, f => ({ ...f, [n]: false }))
      await say1($, `✓ ${n} 목록에서 뺐어요 (파일은 그대로)`)
    }
    const applyPreset = (k: string) => async () => {
      await update($, on, () =>
        Object.fromEntries(
          Object.keys(D.INFO).map(n => [n, (D.PRESETS[k] ?? []).includes(n)]),
        ),
      )
      await say1($, `✓ 프리셋 "${k}" 골랐어요 (적용을 누르면 기록)`)
    }

    // 좁으면(글자 칸 70 미만) 탭 이름을 줄인다
    const narrow = (e.props.bodyColumns ?? 80) < 70
    const tabButton = (t: Tab, label: string) => (
      <Button key={`tab-${t}`} label={current === t ? `[${label}]` : label} onPress={setTab(t)} />
    )
    // 한 줄: 왼쪽 내용은 늘어나고 버튼은 오른쪽 끝
    const row = (key: string, left: RenderChildren, right?: RenderChildren) => (
      <Box key={key} flexDirection="row" gap={1} alignItems="center">
        <Box flexDirection="row" gap={1} flexGrow={1} flexShrink={1} alignItems="center">{left}</Box>
        {right}
      </Box>
    )

    // 탭 버튼 한 줄 + 오른쪽 접기/펼치기. 접으면 이 줄만 남는다.
    const head = row(
      'head',
      <Box flexDirection="row" gap={1} alignItems="center">
        {narrow ? null : <Text bold>skillbox git</Text>}
        {tabButton('team', narrow ? '팀원' : '팀원·폴더')}
        {tabButton('skills', narrow ? '스킬' : '사용할 스킬')}
        {tabButton('save', '저장')}
      </Box>,
      <Button key="collapse" label={isCollapsed ? '▼ 펼치기' : '▲ 접기'} onPress={() => update($, collapsed, c => !c)} />,
    )

    const changedTop = new Set(fx.changed.map(p => (p.includes('/') ? (p.split('/')[0] ?? p) : p)))
    const teamGroups = joinedList.length
      ? [...D.TEAM, { title: '들어간 팀', members: joinedList.map(j => ({ name: j.from, role: '초대한 사람', path: j.repo })) }]
      : D.TEAM
    const inviteErr = checkInviteId(invDraft)
    const repoFull = `${D.ACCOUNT}/${D.REPO}`
    const sendInvite = async (v: string) => {
      const err = checkInviteId(v)
      if (err || !v.trim()) return say1($, err || '⚠️ 깃허브 아이디를 넣어 주세요 → 친구 깃허브 아이디')
      await update($, inviteDraft, () => '')
      await say1($, `↗ ${v.trim()} 초대를 채팅으로 보냈어요`)
      return $.prompt.submit({ text: `/git invite ${v.trim()}` })
    }
    // 폴더 목록은 기본 5줄, 나머지는 "+N개 더"로 펼침
    const allEntries = D.ENTRIES
    const showAll = !!fold.entriesAll
    const shownEntries = showAll ? allEntries : allEntries.slice(0, 5)
    const teamView = (
      <Box flexDirection="column">
        {invList.map(inv =>
          row(
            `inv-${inv.id}`,
            <Text>📨 {inv.from}/{inv.repo.split('/')[1] ?? inv.repo} 초대</Text>,
            <Box flexDirection="row" gap={1} alignItems="center">
              <Button key={`acc-${inv.id}`} label="수락" onPress={() => answerInvite($, inv, true)} />
              <Button key={`dec-${inv.id}`} label="거절" onPress={() => answerInvite($, inv, false)} />
            </Box>,
          ),
        )}
        {row(
          'team-h',
          <Text bold>팀원</Text>,
          fx.at ? (
            <Box flexDirection="row" gap={1} alignItems="center">
              <Text dimColor>마지막 확인 {fx.at}</Text>
              <Button key="refresh" label="↻" onPress={() => Promise.all([refreshRepo($), loadInvites($)])} />
            </Box>
          ) : (
            <Button key="refresh" label="↻" onPress={() => Promise.all([refreshRepo($), loadInvites($)])} />
          ),
        )}
        {fx.n > 0 &&
          row('new', <Text>🆕 {fx.n}건 · {fx.by} · {fx.when} · {fx.where}</Text>, <Button key="pull" label="받기" onPress={() => pullRepo($)} />)}
        {fx.err ? <Text>{fx.err}</Text> : null}
        {teamGroups.flatMap(g => [
          ...(teamGroups.length > 1 ? [<Text key={`g-${g.title}`} dimColor>{g.title}</Text>] : []),
          ...g.members.map(m => (
            <Text key={`${g.title}-${m.name}-${m.path}`}>
              {m.name} · {m.role} · {m.path}
            </Text>
          )),
        ])}
        {row(
          'invite',
          <Input
            key="invite-id"
            label="팀원 초대"
            placeholder="친구 깃허브 아이디"
            value={invDraft}
            onInput={v => update($, inviteDraft, () => v)}
            onSubmit={v => sendInvite(v)}
          />,
          <Button key="invite-go" label="초대" onPress={() => sendInvite(invDraft)} />,
        )}
        {inviteErr ? <Text>{inviteErr}</Text> : null}
        {row('folder-h', <Box flexDirection="row" gap={1} alignItems="center"><Text bold>폴더</Text><Text dimColor>{repoFull}</Text></Box>)}
        {shownEntries.map(en =>
          row(
            `en-${en.name}`,
            <Text>
              {en.isDir ? '▸ ' : '  '}
              {en.name}
              {changedTop.has(en.name) ? ' •' : ''}
            </Text>,
            <Button key={`get-${en.name}`} label="↓" onPress={() => getEntry($, repoFull, en.name)} />,
          ),
        )}
        {allEntries.length > 5 && (
          <Button
            key="entries-more"
            label={showAll ? '접기' : `+${allEntries.length - 5}개 더`}
            onPress={() => update($, folded, f => ({ ...f, entriesAll: !f.entriesAll }))}
          />
        )}
      </Box>
    )

    // 왼쪽: 프리셋 목록 / 오른쪽: 스킬 줄 (슬라이드 자리 = 켜기·끄기 또는 다운로드)
    const presetList = (
      <Box flexDirection="column">
        <Text dimColor>프리셋</Text>
        {Object.keys(D.PRESETS).map(k => (
          <Button key={`preset-${k}`} label={`${k} (${(D.PRESETS[k] ?? []).length})`} onPress={applyPreset(k)} />
        ))}
      </Box>
    )

    const skillRows = Object.keys(D.INFO)
      .filter(n => !q || n.includes(q.toLowerCase()) || (D.INFO[n] ?? "").includes(q))
      .map(n => (
        <Box key={`sk-${n}`} flexDirection="column">
          <Box flexDirection="row" gap={1} alignItems="center">
            {inst[n] ? (
              <Button
                key={`sw-${n}`}
                label={flags[n] ? `● 켜짐 ${n}` : `○ 꺼짐 ${n}`}
                onPress={toggleSkill(n)}
              />
            ) : (
              <Button
                key={`dl-${n}`}
                label={busyMap[n] ? `… 설치 중 ${n}` : `↓ 설치 ${n}`}
                onPress={busyMap[n] ? () => undefined : download(n)}
              />
            )}
            {inst[n] && (
              <Button key={`rm-${n}`} label="🗑" onPress={remove(n)} />
            )}
            <Text dimColor>{D.INFO[n]}</Text>
          </Box>
          {failMap[n] && <Text>{failMap[n]}</Text>}
        </Box>
      ))

    const skillsView = (
      <Box flexDirection="column">
        {row('skills-h', <Text bold>사용할 스킬</Text>)}
        {(
          <Box flexDirection="column">
            <Input
              key="skill-query"
              placeholder="스킬 이름이나 설명"
              value={q}
              onInput={v => update($, query, () => v)}
              onSubmit={() => undefined}
            />
            <Box flexDirection="row" gap={1} alignItems="center">
              {presetList}
              <Box flexDirection="column">
                {skillRows}
                <Box flexDirection="row" gap={1} alignItems="center">
                  <Button key="apply" label="적용 ↗" onPress={() => void say1($, '↗ 스킬 설정을 채팅으로 보냈어요 (이 프로젝트에 기록)').then(() => $.prompt.submit({
                    text: `이 프로젝트 스킬 설정 적용 — 켜기: ${Object.keys(D.INFO).filter(n => flags[n] && inst[n]).join(', ') || '없음'} / 끄기: ${Object.keys(D.INFO).filter(n => !flags[n] && inst[n]).join(', ') || '없음'}`,
                  }))} />
                  <Button key="more" label="더보기 ↗" onPress={() => void say1($, '↗ 스킬 찾기를 채팅으로 보냈어요').then(say('스킬 더 찾아줘 (내 계정·깃허브 skillbox·공개 스킬에서 검색)'))} />
                </Box>
              </Box>
            </Box>
          </Box>
        )}
      </Box>
    )

    // 저장 탭: 패널 안에서 끝 (스레드를 따로 열지 않음). 모든 버튼은 git·gh를 직접 실행한다.
    const target = chosen[vis] ?? repoList.find(r => r.visibility === vis)?.name ?? ''
    const targetFull = target ? `${D.ACCOUNT}/${target}` : si.origin
    const saveView = (
      <Box flexDirection="column">
        {row(
          'save-h',
          <Box flexDirection="row" gap={1} alignItems="center">
            <Text bold>저장</Text>
            <Text dimColor>
              마지막 커밋 {si.lastCommit || '없음'} · 마지막 푸시 {si.lastPush || '없음'}
            </Text>
          </Box>,
          <Box flexDirection="row" gap={1} alignItems="center">
            <Button key="commit" label="커밋" onPress={() => (cOpen ? doCommit($, cMsg) : update($, commitOpen, () => true))} />
            <Button key="push" label="푸시" onPress={() => doPush($, targetFull)} />
          </Box>,
        )}
        {cOpen && (
          <Box flexDirection="row" gap={1} alignItems="center">
            <Input
              key="commit-msg"
              label="커밋 메시지"
              placeholder="비우면 '이 대화 진행 상황'"
              value={cMsg}
              onInput={v => update($, commitMsg, () => v)}
              onSubmit={v => doCommit($, v)}
            />
            <Button key="commit-go" label="커밋하기" onPress={() => doCommit($, cMsg)} />
            <Button key="commit-cancel" label="취소" onPress={() => update($, commitOpen, () => false)} />
          </Box>
        )}
        {row(
          'repo-h',
          <Box flexDirection="row" gap={1} alignItems="center">
            <Text bold>저장소</Text>
            <Text>{targetFull || '없음'}</Text>
          </Box>,
          <Button
            key="vis-toggle"
            label={vis === 'public' ? '○ 프라이빗 · ● 퍼블릭' : '● 프라이빗 · ○ 퍼블릭'}
            onPress={() => update($, visibility, v => (v === 'public' ? 'private' : 'public') as Visibility)}
          />,
        )}
        <Box flexDirection="row" gap={1} alignItems="center">
          {repoList.filter(r => r.visibility === vis).map(r => (
            <Button
              key={`repo-${r.name}`}
              label={`${target === r.name ? '●' : '○'} ${r.name}`}
              onPress={() => update($, picked, p => ({ ...p, [vis]: r.name }))}
            />
          ))}
          {repoList.filter(r => r.visibility === vis).length === 0 && (
            <Text dimColor>{vis === 'private' ? '프라이빗' : '퍼블릭'} 저장소가 없어요.</Text>
          )}
        </Box>
        <Input
          key="new-repo"
          label="저장소 추가"
          placeholder="dungeon-guardian (영문·숫자·- _ .)"
          value={text}
          onInput={v => update($, draft, () => v)}
          onSubmit={v => createRepo($, v, vis)}
        />
        {editing ? (
          <Box flexDirection="row" gap={1} alignItems="center">
            <Input key="id-name" label="이름" value={nDraft} onInput={v => update($, nameDraft, () => v)} onSubmit={() => setIdentity($, nDraft, eDraft)} />
            <Input key="id-email" label="이메일" value={eDraft} onInput={v => update($, emailDraft, () => v)} onSubmit={() => setIdentity($, nDraft, eDraft)} />
            <Button key="id-save" label="저장" onPress={() => setIdentity($, nDraft, eDraft)} />
            <Button key="id-cancel" label="취소" onPress={() => update($, idEdit, () => false)} />
          </Box>
        ) : (
          row(
            'id-h',
            <Box flexDirection="row" gap={1} alignItems="center">
              <Text bold>커밋 이름</Text>
              <Text dimColor>
                {si.name || '없음'} · {si.email || '없음'}
              </Text>
            </Box>,
            <Button
              key="id-edit"
              label="수정"
              onPress={async () => {
                await update($, nameDraft, () => si.name)
                await update($, emailDraft, () => si.email)
                await update($, idEdit, () => true)
              }}
            />,
          )
        )}
      </Box>
    )

    const body =
      current === 'team'
        ? teamView
        : current === 'skills'
          ? skillsView
          : saveView

    // 결과 한 줄: "✓ 푸시 완료 23:50" / "⚠️ 오류 → 해결"
    const resultLine =
      res || msg || D.errors.length ? (
        <Box flexDirection="column">
          {res || msg ? <Text>{res || msg}</Text> : null}
          {D.errors.map(line => <Text key={`err-${line}`}>{line}</Text>)}
        </Box>
      ) : null

    if (isCollapsed) {
      return (
        <Box flexDirection="column" borderStyle="round" paddingX={1}>
          {head}
          {resultLine}
        </Box>
      )
    }

    return (
      <Box flexDirection="column" borderStyle="round" paddingX={1}>
        {head}
        {body}
        {resultLine}
      </Box>
    )
  })
}
