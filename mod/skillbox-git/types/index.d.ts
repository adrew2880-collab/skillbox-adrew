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
    }
  }
}
