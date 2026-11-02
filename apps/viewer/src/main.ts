import { createApp } from 'vue'
import App from './App.vue'
import Shell from './Shell.vue'
import './style.css'

const officialShell = new URLSearchParams(location.search).get('shell') === 'official'
if (officialShell) {
  const u = new URL(location.href)
  // 官方 MainView 是 1200×800；不要走侧栏 450×300 的缩放。
  u.searchParams.set('scale', '1')
  u.searchParams.set('runtime', '1')
  if (!u.searchParams.has('bg')) u.searchParams.set('bg', '383838')
  history.replaceState(null, '', u)
}
createApp(officialShell ? Shell : App).mount('#app')
