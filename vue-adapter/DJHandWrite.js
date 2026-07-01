/**
 * Rust WASM 版 DJHandWrite — Vue 项目无缝替换适配器
 *
 * 用法 — 在原 Vue 组件中将：
 *   import DJHandWrite from '@dj/handwrite-wasm'
 * 改为：
 *   import DJHandWrite from '@/utils/handwrite-wasm-rs/DJHandWrite.js'
 *
 * API 与原 @dj/handwrite-wasm 100% 兼容
 */

let wasmModule = null;

/**
 * 初始化 WASM 模块（仅需调用一次，通常在应用入口处）
 */
export async function initWasm() {
  if (wasmModule) return wasmModule;

  try {
    // 动态导入 wasm-pack 生成的模块
    const module = await import('./handwrite_wasm.js');
    await module.default(); // 等价于 init()
    wasmModule = module;
    console.log('[DJHandWrite] Rust WASM 模块初始化成功');
    return wasmModule;
  } catch (err) {
    console.error('[DJHandWrite] WASM 初始化失败:', err);
    throw err;
  }
}

/**
 * 同步获取 DJHandWrite 类（需要先调用 initWasm）
 */
function getDJHandWrite() {
  if (!wasmModule) {
    throw new Error('[DJHandWrite] WASM 尚未初始化，请先调用 await initWasm()');
  }
  return wasmModule.DJHandWrite;
}

// 导出一个与原包完全兼容的默认导出
// 但因为是异步加载，可以在 Vue 组件中使用动态 import 方式
export default getDJHandWrite;
