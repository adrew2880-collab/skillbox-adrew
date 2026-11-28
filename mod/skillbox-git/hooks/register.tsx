import { atom, read, update } from 'claude-code'
import type { Register } from 'claude-code'

import type { Tab, Visibility } from '../types'

const PLUGIN = 'skillbox-git'
const PANE = 'skillbox-git'
const ACCOUNT = 'adrew2880-collab'
const REPO = 'skillbox-adrew'

const tab = atom({ plugin: PLUGIN, key: 'tab' } as const, 'main' as Tab, {
  shape: 'tab-1',
})
const on = atom(
  { plugin: PLUGIN, key: 'on' } as const,
  { git: true } as Record<string, boolean>,
  { shape: 'on-1' },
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

// Data from the skillbox-adrew repo (sources.json, presets/, skills/) at build time.
const TEAM = [
  { title: '관리', members: [{ name: ACCOUNT, role: '관리자', path: '/ (전체)' }] },
]
const INFO: Record<string, string> = {
  'codex-duo': '코덱스 모드',
  'codex-duo-code': '코덱스 코딩',
  'codex-duo-art': '코덱스 그림',
  git: '/git 명령·창',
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
      'codex-duo',
      'codex-duo-code',
      'codex-duo-art',
      'git',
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

export const register: Register = on_ => {
  on_('session.start', async ($, e, next) => {
    await $.command.register({
      name: 'git',
      description: 'skillbox git 창을 연다',
    })
    void $.ui.open({ id: PANE, title: 'skillbox git' })

    return next(e)
  })

  on_('command.run', { command: 'git' }, async $ => {
    await $.ui.open({ id: PANE, title: 'skillbox git' })

    return { text: '깃 창을 열었어요.' }
  })

  on_('ui.render', { component: 'Pane', requestId: PANE }, async ($, e) => {
    const { Box, Text, Button, Input } = $.ui.resolve(e)
    const current = await read($, tab)
    const flags = await read($, on)
    const fold = await read($, folded)
    const q = await read($, query)
    const text = await read($, draft)
    const vis = await read($, visibility)
    const chosen = await read($, picked)

    const say = (line: string) => () => $.prompt.submit({ text: line })
    const setTab = (t: Tab) => () => update($, tab, () => t)
    const toggleFold = (k: string) => () =>
      update($, folded, f => ({ ...f, [k]: !f[k] }))
    const toggleSkill = (n: string) => () =>
      update($, on, f => ({ ...f, [n]: !f[n] }))
    const applyPreset = (k: string) => () =>
      update($, on, () =>
        Object.fromEntries(
          Object.keys(INFO).map(n => [n, PRESETS[k].includes(n)]),
        ),
      )

    const tabButton = (t: Tab, label: string) => (
      <Button key={`tab-${t}`} label={current === t ? `[${label}]` : label} onPress={setTab(t)} />
    )

    const head = (
      <Box flexDirection="row" gap={1}>
        {tabButton('main', '메인')}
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
          TEAM.map(g => (
            <Box key={g.title} flexDirection="column">
              <Text dimColor>{g.title}</Text>
              {g.members.map(m => (
                <Text key={m.name}>
                  {m.name} · {m.role} · {m.path}
                </Text>
              ))}
            </Box>
          ))}
      </Box>
    )

    const folderView = (
      <Box flexDirection="column">
        <Box flexDirection="row" gap={1}>
          <Text bold>폴더</Text>
          <Text dimColor>{REPOS[0].name}</Text>
          <Button key="fold-folder" label={fold.folder ? '▼' : '▲'} onPress={toggleFold('folder')} />
        </Box>
        {!fold.folder &&
          ENTRIES.map(en => (
            <Box key={en.name} flexDirection="row" gap={1}>
              <Text>
                {en.isDir ? '▸ ' : '  '}
                {en.name}
              </Text>
              <Button
                key={`get-${en.name}`}
                label={en.isDir ? '가져오기' : '받기'}
                onPress={say(
                  `깃허브 ${ACCOUNT}/${REPO}의 ${en.name}${en.isDir ? ' 폴더 가져와줘' : ' 파일 받아줘'}`,
                )}
              />
            </Box>
          ))}
      </Box>
    )

    const skillRows = Object.keys(INFO)
      .filter(n => !q || n.includes(q.toLowerCase()) || INFO[n].includes(q))
      .map(n => (
        <Box key={`sk-${n}`} flexDirection="row" gap={1}>
          <Button
            key={`sw-${n}`}
            label={`${flags[n] ? '[켜짐]' : '[꺼짐]'} ${n}`}
            onPress={toggleSkill(n)}
          />
          <Text dimColor>{INFO[n]}</Text>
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
              {Object.keys(PRESETS).map(k => (
                <Button key={`preset-${k}`} label={`프리셋 ${k}`} onPress={applyPreset(k)} />
              ))}
              <Button key="apply" label="적용 ↗" onPress={() => $.prompt.submit({
                text: `이 프로젝트 스킬 설정 적용 — 켜기: ${Object.keys(INFO).filter(n => flags[n]).join(', ') || '없음'} / 끄기: ${Object.keys(INFO).filter(n => !flags[n]).join(', ') || '없음'}`,
              })} />
            </Box>
            {skillRows}
            <Button
              key="more"
              label="더보기…"
              onPress={say('스킬 더 찾아줘 (내 계정·깃허브 skillbox·공개 스킬에서 검색)')}
            />
          </Box>
        )}
      </Box>
    )

    const mainView = (
      <Box flexDirection="column" gap={1}>
        {teamView}
        {folderView}
        {skillsView}
      </Box>
    )

    const saveView = (
      <Box flexDirection="column" gap={1}>
        <Text bold>작업 스레드 저장</Text>
        <Text dimColor>프로젝트 · 저장 계정 {ACCOUNT}</Text>
        <Box flexDirection="row" gap={1}>
          <Button key="commit" label="커밋" onPress={say(`/git commit --repo ${ACCOUNT}/${REPO} (이 대화 진행 상황)`)} />
          <Button key="push" label="푸시" onPress={say(`/git push --repo ${ACCOUNT}/${REPO} (이 대화 진행 상황)`)} />
        </Box>
        <Box flexDirection="row" gap={1}>
          <Button
            key="vis-public"
            label={vis === 'public' ? '[퍼블릭]' : '퍼블릭'}
            onPress={() => update($, visibility, () => 'public' as Visibility)}
          />
          <Button
            key="vis-private"
            label={vis === 'private' ? '[프라이빗]' : '프라이빗'}
            onPress={() => update($, visibility, () => 'private' as Visibility)}
          />
        </Box>
        <Text>저장할 곳</Text>
        {REPOS.filter(r => r.visibility === vis).map(r => (
          <Button
            key={`repo-${r.name}`}
            label={`${chosen[vis] === r.name || !chosen[vis] ? '●' : '○'} ${r.name} · ${r.date}`}
            onPress={() => update($, picked, p => ({ ...p, [vis]: r.name }))}
          />
        ))}
        {REPOS.filter(r => r.visibility === vis).length === 0 && (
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

    return (
      <Box flexDirection="column" borderStyle="round" paddingX={1}>
        {head}
        {current === 'main' ? mainView : saveView}
      </Box>
    )
  })
}
