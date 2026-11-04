import { createApp } from 'vue'
import App from './App.vue'
import Shell from './Shell.vue'
import './style.css'

const params = new URLSearchParams(location.search)
// 默认就是编辑器工作区（官方壳 + Library + 文档工作区）。
// 旧查看器只作为调试入口保留：?shell=viewer 或 ?viewer=1。
const useViewer = params.get('shell') === 'viewer' || params.get('viewer') === '1'
if (!useViewer) {
  const u = new URL(location.href)
  // 官方 MainView 是 1200×800；不要走侧栏 450×300 的缩放。
  u.searchParams.set('scale', '1')
  u.searchParams.set('runtime', '1')
  if (!u.searchParams.has('bg')) u.searchParams.set('bg', '383838')
  history.replaceState(null, '', u)
}
createApp(useViewer ? App : Shell).mount('#app')
