<script setup lang="ts">
import { ref, onUnmounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';

type Entry = { name?: string; pid?: number; running: boolean };
type KillResult = { success: boolean; message: string };

const names = ref<string>('');
const pids = ref<string>('');
const entries = ref<Entry[]>([]);
const alertMsg = ref<string>('');
const alertType = ref<'success' | 'error'>('success');
let timer: number | null = null;

async function refresh() {
  const nameList = names.value.split(',').map(s => s.trim()).filter(Boolean);
  const pidList = pids.value.split(',').map(s => parseInt(s)).filter(n => !Number.isNaN(n));
  entries.value = await invoke<Entry[]>('monitor_status', { names: nameList, pids: pidList });
}

function start() {
  if (timer) return;
  refresh();
  timer = window.setInterval(refresh, 2000);
}

function stop() {
  if (timer) { window.clearInterval(timer); timer = null; }
}

async function killProcess(pid?: number) {
  if (!pid) return;
  
  try {
    const result = await invoke<KillResult>('kill_process', { pid });
    alertMsg.value = result.message;
    alertType.value = result.success ? 'success' : 'error';
    
    setTimeout(() => {
      alertMsg.value = '';
    }, 3000);
    
    if (result.success) {
      setTimeout(refresh, 500);
    }
  } catch (err) {
    alertMsg.value = `错误: ${err}`;
    alertType.value = 'error';
    setTimeout(() => {
      alertMsg.value = '';
    }, 3000);
  }
}

onUnmounted(stop);
</script>

<template>
  <div class="min-h-screen bg-[#0d1117]">
    <div class="container mx-auto px-4 py-8">
      <!-- 标题 -->
      <div class="text-center mb-8">
        <h1 class="text-4xl font-bold text-[#c9d1d9] mb-2">软件监控平台</h1>
        <p class="text-[#8b949e]">实时监控系统进程状态</p>
      </div>

      <!-- 控制面板 -->
      <div class="max-w-4xl mx-auto bg-[#161b22] border border-[#30363d] rounded-lg shadow-lg p-6 mb-6">
        <!-- 提示消息 -->
        <div v-if="alertMsg" 
          class="mb-4 px-4 py-3 rounded-md flex items-center gap-2"
          :class="alertType === 'success' 
            ? 'bg-[#238636]/10 text-[#3fb950] border border-[#238636]/30' 
            : 'bg-[#da3633]/10 text-[#f85149] border border-[#da3633]/30'"
        >
          <svg v-if="alertType === 'success'" class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z" />
          </svg>
          <svg v-else class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
          </svg>
          <span>{{ alertMsg }}</span>
        </div>
        
        <div class="grid grid-cols-1 md:grid-cols-2 gap-4 mb-4">
          <!-- 按名称输入 -->
          <div>
            <label class="block text-sm font-medium text-[#c9d1d9] mb-2">
              <span class="flex items-center gap-2">
                <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M7 7h.01M7 3h5c.512 0 1.024.195 1.414.586l7 7a2 2 0 010 2.828l-7 7a2 2 0 01-2.828 0l-7-7A1.994 1.994 0 013 12V7a4 4 0 014-4z" />
                </svg>
                按进程名称（支持模糊搜索）
              </span>
            </label>
            <input 
              v-model="names" 
              placeholder="例如: Finder, Chrome, node" 
              class="w-full px-3 py-2 bg-[#0d1117] border border-[#30363d] rounded-md text-[#c9d1d9] placeholder-[#6e7681] focus:outline-none focus:ring-2 focus:ring-[#1f6feb] focus:border-[#1f6feb] transition"
            />
          </div>

          <!-- 按PID输入 -->
          <div>
            <label class="block text-sm font-medium text-[#c9d1d9] mb-2">
              <span class="flex items-center gap-2">
                <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M7 20l4-16m2 16l4-16M6 9h14M4 15h14" />
                </svg>
                按进程 PID
              </span>
            </label>
            <input 
              v-model="pids" 
              placeholder="例如: 123, 456, 789" 
              class="w-full px-3 py-2 bg-[#0d1117] border border-[#30363d] rounded-md text-[#c9d1d9] placeholder-[#6e7681] focus:outline-none focus:ring-2 focus:ring-[#1f6feb] focus:border-[#1f6feb] transition"
            />
          </div>
        </div>

        <!-- 操作按钮 -->
        <div class="flex gap-3">
          <button 
            @click="start" 
            class="flex-1 px-4 py-2.5 bg-[#238636] hover:bg-[#2ea043] text-white font-semibold rounded-md transition-colors duration-150 flex items-center justify-center gap-2"
          >
            <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M14.752 11.168l-3.197-2.132A1 1 0 0010 9.87v4.263a1 1 0 001.555.832l3.197-2.132a1 1 0 000-1.664z" />
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
            </svg>
            启动监控
          </button>
          <button 
            @click="stop" 
            class="flex-1 px-4 py-2.5 bg-[#21262d] hover:bg-[#30363d] border border-[#30363d] text-[#c9d1d9] font-semibold rounded-md transition-colors duration-150 flex items-center justify-center gap-2"
          >
            <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 10a1 1 0 011-1h4a1 1 0 011 1v4a1 1 0 01-1 1h-4a1 1 0 01-1-1v-4z" />
            </svg>
            停止监控
          </button>
        </div>
      </div>

      <!-- 结果表格 -->
      <div class="max-w-4xl mx-auto bg-[#161b22] border border-[#30363d] rounded-lg shadow-lg overflow-hidden">
        <div class="overflow-x-auto">
          <table class="w-full">
            <thead>
              <tr class="bg-[#0d1117] border-b border-[#30363d]">
                <th class="px-6 py-3 text-left text-xs font-semibold text-[#8b949e] uppercase tracking-wider">
                  <div class="flex items-center gap-2">
                    <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
                    </svg>
                    进程名称
                  </div>
                </th>
                <th class="px-6 py-3 text-left text-xs font-semibold text-[#8b949e] uppercase tracking-wider">
                  <div class="flex items-center gap-2">
                    <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M7 20l4-16m2 16l4-16M6 9h14M4 15h14" />
                    </svg>
                    PID
                  </div>
                </th>
                <th class="px-6 py-3 text-left text-xs font-semibold text-[#8b949e] uppercase tracking-wider">
                  <div class="flex items-center gap-2">
                    <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z" />
                    </svg>
                    运行状态
                  </div>
                </th>
                <th class="px-6 py-3 text-left text-xs font-semibold text-[#8b949e] uppercase tracking-wider">
                  操作
                </th>
              </tr>
            </thead>
            <tbody>
              <tr 
                v-if="entries.length === 0"
                class="border-b border-[#30363d]"
              >
                <td colspan="4" class="px-6 py-12 text-center text-[#8b949e]">
                  <div class="flex flex-col items-center gap-3">
                    <svg class="w-12 h-12 text-[#6e7681]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M20 13V6a2 2 0 00-2-2H6a2 2 0 00-2 2v7m16 0v5a2 2 0 01-2 2H6a2 2 0 01-2-2v-5m16 0h-2.586a1 1 0 00-.707.293l-2.414 2.414a1 1 0 01-.707.293h-3.172a1 1 0 01-.707-.293l-2.414-2.414A1 1 0 006.586 13H4" />
                    </svg>
                    <p class="text-base font-medium">暂无监控数据</p>
                    <p class="text-sm">请输入进程名称或 PID 并点击"启动监控"</p>
                  </div>
                </td>
              </tr>
              <tr 
                v-for="(e, i) in entries" 
                :key="i"
                class="border-b border-[#30363d] hover:bg-[#0d1117] transition-colors"
              >
                <td class="px-6 py-3 text-[#c9d1d9] font-mono text-sm">
                  {{ e.name ?? '-' }}
                </td>
                <td class="px-6 py-3 text-[#8b949e] font-mono text-sm">
                  {{ e.pid ?? '-' }}
                </td>
                <td class="px-6 py-3">
                  <span 
                    class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-xs font-medium"
                    :class="e.running 
                      ? 'bg-[#238636]/10 text-[#3fb950] border border-[#238636]/30' 
                      : 'bg-[#da3633]/10 text-[#f85149] border border-[#da3633]/30'"
                  >
                    <span 
                      class="w-1.5 h-1.5 rounded-full"
                      :class="e.running ? 'bg-[#3fb950]' : 'bg-[#f85149]'"
                    ></span>
                    {{ e.running ? '运行中' : '未运行' }}
                  </span>
                </td>
                <td class="px-6 py-3">
                  <button
                    v-if="e.pid && e.running"
                    @click="killProcess(e.pid)"
                    class="px-3 py-1.5 bg-[#da3633] hover:bg-[#f85149] text-white text-xs font-medium rounded-md transition-colors duration-150 flex items-center gap-1.5"
                    title="终止进程"
                  >
                    <svg class="w-3.5 h-3.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
                    </svg>
                    终止
                  </button>
                  <span v-else class="text-[#6e7681] text-xs">-</span>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      <!-- 底部信息 -->
      <div class="text-center mt-6 text-[#8b949e] text-sm">
        <p>刷新频率: 2秒 | 共监控 {{ entries.length }} 个进程</p>
      </div>
    </div>
  </div>
</template>
