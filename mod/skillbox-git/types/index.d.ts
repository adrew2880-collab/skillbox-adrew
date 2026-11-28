export type Tab = 'team' | 'skills' | 'save'
export type Visibility = 'public' | 'private'

declare module 'claude-code' {
  interface PluginState {
    'skillbox-git': {
      tab: Shaped<Tab>
      on: Shaped<Record<string, boolean>>
      installed: Shaped<Record<string, boolean>>
      folded: Shaped<Record<string, boolean>>
      query: Shaped<string>
      draft: Shaped<string>
      visibility: Shaped<Visibility>
      picked: Shaped<Record<string, string>>
      busy: Shaped<Record<string, boolean>>
      failed: Shaped<Record<string, string>>
      rev: Shaped<number>
      invites: Shaped<{ id: number; from: string; repo: string }[]>
      joined: Shaped<{ from: string; repo: string }[]>
      fetched: Shaped<{ at: string; n: number; by: string; when: string; where: string; changed: string[]; err: string }>
      inviteDraft: Shaped<string>
      teamMsg: Shaped<string>
      collapsed: Shaped<boolean>
      commitOpen: Shaped<boolean>
      commitMsg: Shaped<string>
      idEdit: Shaped<boolean>
      nameDraft: Shaped<string>
      emailDraft: Shaped<string>
      saveInfo: Shaped<{ name: string; email: string; origin: string; lastCommit: string; lastPush: string }>
      result: Shaped<string>
      made: Shaped<{ name: string; visibility: Visibility }[]>
    }
  }
}
