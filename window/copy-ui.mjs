// 확정 디자인(skills/git/ui/*.html)을 그대로 창에 넣는다. 디자인은 그 파일만 고친다.
import { cpSync, mkdirSync, existsSync, readdirSync } from 'node:fs';

const ui = new URL('./ui/', import.meta.url);
for (const f of ['main.html', 'thread-save.html']) {
  cpSync(new URL('../skills/git/ui/' + f, import.meta.url), new URL(f, ui));
}

// 아이콘 글꼴(Tabler)을 창 안에 같이 넣는다. 없으면 HTML이 글자 아이콘으로 대체한다.
const tb = new URL('./node_modules/@tabler/icons-webfont/dist/', import.meta.url);
if (existsSync(tb)) {
  mkdirSync(new URL('tabler/fonts/', ui), { recursive: true });
  cpSync(new URL('tabler-icons.min.css', tb), new URL('tabler/tabler-icons.min.css', ui));
  for (const f of readdirSync(new URL('fonts/', tb))) {
    if (f.endsWith('.woff2')) cpSync(new URL('fonts/' + f, tb), new URL('tabler/fonts/' + f, ui));
  }
}
console.log('ui copied');
