/**
 * Rust WASM 版 DJHandWrite — Vue 3 集成适配器
 *
 * ===== 集成步骤 =====
 *
 * Step 1 — 复制文件到 Vue 项目:
 *   将以下文件复制到 src/utils/handwrite-wasm-rs/:
 *     - handwrite_wasm.js        (wasm-pack 生成的 JS 绑定)
 *     - handwrite_wasm_bg.wasm   (WASM 二进制)
 *     - init.js                   (本文件)
 *
 * Step 2 — 在 main.js 中初始化（应用启动时）:
 *   import { initHandWriteWasm } from '@/utils/handwrite-wasm-rs/init.js'
 *   await initHandWriteWasm()
 *
 * Step 3 — 在签名组件中使用（signatureWriteNew.vue）:
 *   将:
 *     import DJHandWrite from '@dj/handwrite-wasm'
 *   改为:
 *     import { getDJHandWrite } from '@/utils/handwrite-wasm-rs/init.js'
 *   并将:
 *     this.handWrite = new DJHandWrite()
 *   改为:
 *     const DJHandWrite = getDJHandWrite()
 *     this.handWrite = new DJHandWrite()
 *
 * ===== API 兼容性 =====
 * 以下所有方法与原 @dj/handwrite-wasm 完全兼容:
 *   new DJHandWrite()                         构造函数
 *   set_config({color, pen_width, canvas_width, canvas_height})
 *   set_config_pen_width(width)               设置笔宽
 *   set_config_pen_color(color)               设置颜色
 *   draw_water_text(text)                     在 .canvasIdBg 元素上绘制水印文字
 *   w_insert_point(x, y)                      插入笔迹点 -> 返回点数
 *   z_end(x, y)                               结束当前笔迹段
 *   draw(ctx)                                 渲染全部笔迹
 *   reset()                                   重置当前笔迹
 *   clear()                                   清空全部笔迹
 *   erase_storage(x, y, ctx)                  橡皮擦擦除
 *   export_svg()                              导出 SVG 字符串
 *   stroke_count()                            笔迹段总数 (新增)
 *   current_points_count()                    当前段点数 (新增)
 *
 * ⚠️ 与原版的差异:
 *   - 移除了 set_water_text()（原版也不存在该方法）
 *   - draw_water_text(text) 接受 text 参数，直接在 DOM 的 .canvasIdBg / #bg-canvas 元素上绘制
 */

let DJHandWriteClass = null;

/**
 * 初始化 WASM 模块
 * 应在应用启动时调用一次，例如在 main.js 中:
 *   await initHandWriteWasm()
 */
export async function initHandWriteWasm() {
  if (DJHandWriteClass) return DJHandWriteClass;

  try {
    const module = await import('./handwrite_wasm.js');
    // wasm-pack 的 default export 是初始化函数
    await module.default();
    DJHandWriteClass = module.DJHandWrite;
    console.log('[HandWrite-Rust] WASM 模块初始化成功');
    return DJHandWriteClass;
  } catch (err) {
    console.error('[HandWrite-Rust] WASM 初始化失败:', err);
    throw err;
  }
}

/**
 * 获取 DJHandWrite 构造函数
 * 返回的类用法与原 @dj/handwrite-wasm 完全一致: new XXX()
 */
export function getDJHandWrite() {
  if (!DJHandWriteClass) {
    throw new Error(
      '[HandWrite-Rust] WASM 尚未初始化。请在应用入口处先调用 await initHandWriteWasm()'
    );
  }
  return DJHandWriteClass;
}

/**
 * 检查 WASM 是否已就绪
 */
export function isWasmReady() {
  return DJHandWriteClass !== null;
}
