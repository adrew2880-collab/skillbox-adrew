import { atom, read, update } from 'claude-code'
import type { Register } from 'claude-code'

import type { Tab, Visibility } from '../types'

const PLUGIN = 'skillbox-git'
const PANE = 'skillbox-git'
const ACCOUNT = 'adrew2880-collab'
const REPO = 'skillbox-adrew'
const VERSION = '0.7.0'

const tab = atom({ plugin: PLUGIN, key: 'tab' } as const, 'team' as Tab, {
  shape: 'tab-1',
})
const on = atom(
  { plugin: PLUGIN, key: 'on' } as const,
  { git: true } as Record<string, boolean>,
  { shape: 'on-1' },
)
const installed = atom(
  { plugin: PLUGIN, key: 'installed' } as const,
  { git: true } as Record<string, boolean>,
  { shape: 'installed-1' },
)
const folded = atom(
  { plugin: PLUGIN, key: 'folded' } as const,
  {} as Record<string, boolean>,
  { shape: 'folded-1' },
)
const query = atom({ plugin: PLUGIN, key: 'query' } as const, '', {
  shape: 'query-1',
})
const draft = atom({ plugin: PLUGIN, key: 'draft' } as const, '', {
  shape: 'draft-1',
})
const visibility = atom(
  { plugin: PLUGIN, key: 'visibility' } as const,
  'private' as Visibility,
  { shape: 'visibility-1' },
)
const picked = atom(
  { plugin: PLUGIN, key: 'picked' } as const,
  {} as Record<string, string>,
  { shape: 'picked-1' },
)
// 설치 진행 중인 스킬 (다운로드 버튼 → "설치 중…")
const busy = atom(
  { plugin: PLUGIN, key: 'busy' } as const,
  {} as Record<string, boolean>,
  { shape: 'busy-1' },
)
// 설치 실패 시 그 자리 아래에 보여 줄 ⚠️ 한 줄
const failed = atom(
  { plugin: PLUGIN, key: 'failed' } as const,
  {} as Record<string, string>,
  { shape: 'failed-1' },
)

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
const rev = atom({ plugin: PLUGIN, key: 'rev' } as const, 0, { shape: 'rev-1' })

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

export const register: Register = on_ => {
  on_('session.start', async ($, e, next) => {
    await $.command.register({
      name: 'git',
      description: 'skillbox git 창을 연다',
    })
    void $.ui.open({ id: PANE, title: 'skillbox git' })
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

  on_('command.run', { command: 'git' }, async ($, e) => {
    await $.ui.open({ id: PANE, title: 'skillbox git' })
    // /git 만 치면 창만 연다. /git use … 처럼 뒤에 말이 있으면 git 스킬이 처리하게 모델에 넘긴다.
    if (!e.args.trim()) return { text: '깃 창을 열었어요.' }

    return {
      text: `깃 창을 열었어요. /git ${e.args} 처리 중…`,
      context: [`/git ${e.args} — git 스킬의 해당 절차대로 처리해줘.`],
    }
  })

  on_('ui.render', { component: 'Pane', requestId: PANE }, async ($, e) => {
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

    const say = (line: string) => () => $.prompt.submit({ text: line })
    const setTab = (t: Tab) => () => update($, tab, () => t)
    const toggleFold = (k: string) => () =>
      update($, folded, f => ({ ...f, [k]: !f[k] }))
    // 슬라이드 스위치 자리: 설치 안 된 스킬은 다운로드, 설치됐으면 켜기·끄기
    const toggleSkill = (n: string) => () =>
      update($, on, f => ({ ...f, [n]: !f[n] }))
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
        } else {
          // 슬래시 명령(/git …)은 이 모드의 명령 훅이 가로채므로 글로 요청한다
          await $.prompt.submit({
            text: `git 스킬 7절(/git use)대로 ${n} 스킬을 ${ACCOUNT}/${REPO}에서 ~/.claude/skills/${n}/ 에 설치해줘`,
          })
          // 설치 턴이 끝날 때까지 최대 3분, 3초마다 확인
          for (let i = 0; !ok && i < 60; i++) {
            await $.clock.sleep(3000)
            ok = await $.fs.exists(file)
          }
        }
        if (!ok) throw new Error('not installed')
        await update($, installed, f => ({ ...f, [n]: true }))
        await update($, on, f => ({ ...f, [n]: true }))
      } catch (err) {
        update($, failed, f => ({
          ...f,
          [n]: `⚠️ ${n} 설치 확인 안 됨 → 다시 누르거나 "${n} 스킬 설치해줘"라고 보내 주세요`,
        }))
      } finally {
        update($, busy, f => ({ ...f, [n]: false }))
      }
    }
    // 제거: 설치 기록과 켜짐을 지운다 (쓰레기통 버튼)
    const remove = (n: string) => () => {
      update($, installed, f => ({ ...f, [n]: false }))
      update($, on, f => ({ ...f, [n]: false }))
    }
    const applyPreset = (k: string) => () =>
      update($, on, () =>
        Object.fromEntries(
          Object.keys(D.INFO).map(n => [n, (D.PRESETS[k] ?? []).includes(n)]),
        ),
      )

    const tabButton = (t: Tab, label: string) => (
      <Button key={`tab-${t}`} label={current === t ? `[${label}]` : label} onPress={setTab(t)} />
    )

    // 메인 대화 탭 2개 + 저장 탭 (BRIEF A-3). 스레드에서는 저장 탭만 보여도 된다.
    const head = (
      <Box flexDirection="row" gap={1}>
        {tabButton('team', '팀원·폴더')}
        {tabButton('skills', '사용할 스킬')}
        {tabButton('save', '저장')}
      </Box>
    )

    const teamView = (
      <Box flexDirection="column">
        <Box flexDirection="row" gap={1}>
          <Text bold>팀원</Text>
          <Button key="fold-team" label={fold.team ? '▼' : '▲'} onPress={toggleFold('team')} />
        </Box>
        {!fold.team &&
          D.TEAM.map(g => (
            <Box key={g.title} flexDirection="column">
              <Text dimColor>{g.title}</Text>
              {g.members.map(m => (
                <Text key={m.name}>
                  {m.name} · {m.role} · {m.path}
                </Text>
              ))}
            </Box>
          ))}
        <Box flexDirection="row" gap={1}>
          <Text bold>폴더</Text>
          <Text dimColor>{D.REPOS[0]?.name}</Text>
          <Button key="fold-folder" label={fold.folder ? '▼' : '▲'} onPress={toggleFold('folder')} />
        </Box>
        {!fold.folder &&
          D.ENTRIES.map(en => (
            <Box key={en.name} flexDirection="row" gap={1}>
              <Text>
                {en.isDir ? '▸ ' : '  '}
                {en.name}
              </Text>
              <Button
                key={`get-${en.name}`}
                label={en.isDir ? '↓ 폴더' : '↓ 받기'}
                onPress={say(
                  `깃허브 ${D.ACCOUNT}/${D.REPO}의 ${en.name}${en.isDir ? ' 폴더 가져와줘' : ' 파일 받아줘'}`,
                )}
              />
            </Box>
          ))}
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
          <Box flexDirection="row" gap={1}>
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
        <Box flexDirection="row" gap={1}>
          <Text bold>사용할 스킬</Text>
          <Button key="fold-skills" label={fold.skills ? '▼' : '▲'} onPress={toggleFold('skills')} />
        </Box>
        {!fold.skills && (
          <Box flexDirection="column">
            <Input
              key="skill-query"
              placeholder="스킬 이름이나 설명"
              value={q}
              onInput={v => update($, query, () => v)}
              onSubmit={() => undefined}
            />
            <Box flexDirection="row" gap={1}>
              {presetList}
              <Box flexDirection="column">
                {skillRows}
                <Box flexDirection="row" gap={1}>
                  <Button key="apply" label="적용 ↗" onPress={() => $.prompt.submit({
                    text: `이 프로젝트 스킬 설정 적용 — 켜기: ${Object.keys(D.INFO).filter(n => flags[n] && inst[n]).join(', ') || '없음'} / 끄기: ${Object.keys(D.INFO).filter(n => !flags[n] && inst[n]).join(', ') || '없음'}`,
                  })} />
                  <Button key="more" label="더보기…" onPress={say('스킬 더 찾아줘 (내 계정·깃허브 skillbox·공개 스킬에서 검색)')} />
                </Box>
              </Box>
            </Box>
          </Box>
        )}
      </Box>
    )

    // 저장 탭 (BRIEF 3): 커밋·푸시, 퍼블릭/프라이빗 스위치, 저장소 추가
    const saveView = (
      <Box flexDirection="column" gap={1}>
        <Text bold>작업 스레드 저장</Text>
        <Text dimColor>프로젝트 · 저장 계정 {D.ACCOUNT}</Text>
        <Box flexDirection="row" gap={1}>
          <Button key="commit" label="커밋" onPress={say(`/git commit --repo ${D.ACCOUNT}/${D.REPO} (이 대화 진행 상황)`)} />
          <Button key="push" label="푸시" onPress={say(`/git push --repo ${D.ACCOUNT}/${D.REPO} (이 대화 진행 상황)`)} />
        </Box>
        <Box flexDirection="row" gap={1}>
          <Button
            key="vis-public"
            label={vis === 'public' ? '● 퍼블릭' : '○ 퍼블릭'}
            onPress={() => update($, visibility, () => 'public' as Visibility)}
          />
          <Button
            key="vis-private"
            label={vis === 'private' ? '● 프라이빗' : '○ 프라이빗'}
            onPress={() => update($, visibility, () => 'private' as Visibility)}
          />
        </Box>
        <Text>저장할 곳</Text>
        {D.REPOS.filter(r => r.visibility === vis).map(r => (
          <Button
            key={`repo-${r.name}`}
            label={`${chosen[vis] === r.name || !chosen[vis] ? '●' : '○'} ${r.name} · ${r.date}`}
            onPress={() => update($, picked, p => ({ ...p, [vis]: r.name }))}
          />
        ))}
        {D.REPOS.filter(r => r.visibility === vis).length === 0 && (
          <Text dimColor>{vis === 'private' ? '프라이빗' : '퍼블릭'} 저장소가 없어요.</Text>
        )}
        <Input
          key="new-repo"
          label="저장소 추가"
          placeholder="dungeon-guardian (영문·숫자·- _ .)"
          value={text}
          onInput={v => update($, draft, () => v)}
          onSubmit={v => $.prompt.submit({ text: `/git new ${v.trim()} ${vis}` })}
        />
      </Box>
    )

    // 안내 4줄 (BRIEF D) — 메인 대화에서만 보인다
    const guide = (
      <Box flexDirection="column">
        {GUIDE.map(line => (
          <Text key={line} dimColor>{line}</Text>
        ))}
        {D.errors.map(line => (
          <Text key={`err-${line}`}>{line}</Text>
        ))}
      </Box>
    )

    const body =
      current === 'team'
        ? teamView
        : current === 'skills'
          ? skillsView
          : saveView

    return (
      <Box flexDirection="column" borderStyle="round" paddingX={1}>
        {head}
        {body}
        {current !== 'save' && guide}
      </Box>
    )
  })
}
