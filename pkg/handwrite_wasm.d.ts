/* tslint:disable */
/* eslint-disable */

export class DJHandWrite {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * 清空所有笔迹数据
     */
    clear(): void;
    /**
     * 获取当前笔迹段中的点数
     */
    current_points_count(): number;
    /**
     * 在给定的 Canvas 2D 上下文上渲染所有笔迹
     *
     * 此方法不执行 clearRect - 调用方应在调用此方法前清空画布
     */
    draw(ctx: CanvasRenderingContext2D): void;
    /**
     * 在背景画布上绘制底稿水印文字
     *
     * 会查找 DOM 中的 `.canvasIdBg` 或 `#bg-canvas` 元素，
     * 在其上居中绘制传入的文字（灰色，24px sans-serif）
     */
    draw_water_text(text: string): void;
    /**
     * 擦除指定位置附近的笔迹
     *
     * 会移除所有与 (x, y) 距离在阈值范围内的笔迹段，然后重新渲染剩余笔迹
     */
    erase_storage(x: number, y: number, ctx: CanvasRenderingContext2D): void;
    /**
     * 将所有手写笔迹导出为 SVG 字符串
     */
    export_svg(): string;
    /**
     * 创建一个新的手写组件实例
     */
    constructor();
    /**
     * 重置（结束当前笔迹段并准备新一段）
     */
    reset(): void;
    /**
     * 设置完整配置
     *
     * config 是一个 JS 对象，支持以下字段:
     * - color: string    画笔颜色 (CSS 颜色值，默认 "#000000")
     * - pen_width: number 画笔线宽 (默认 0.5)
     * - canvas_width: number 画布宽度
     * - canvas_height: number 画布高度
     */
    set_config(config: any): void;
    /**
     * 单独设置画笔颜色
     */
    set_config_pen_color(color: string): void;
    /**
     * 单独设置画笔线宽
     */
    set_config_pen_width(width: number): void;
    /**
     * 获取总笔迹段数
     */
    stroke_count(): number;
    /**
     * 向当前笔迹段插入一个点
     *
     * 返回当前笔迹段中已插入的点数
     */
    w_insert_point(x: number, y: number): number;
    /**
     * 结束当前笔迹段
     *
     * 将当前笔迹保存到笔迹列表，并开始一个新的笔迹段
     */
    z_end(x: number, y: number): void;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_djhandwrite_free: (a: number, b: number) => void;
    readonly djhandwrite_clear: (a: number) => void;
    readonly djhandwrite_current_points_count: (a: number) => number;
    readonly djhandwrite_draw: (a: number, b: any) => void;
    readonly djhandwrite_draw_water_text: (a: number, b: number, c: number) => void;
    readonly djhandwrite_erase_storage: (a: number, b: number, c: number, d: any) => void;
    readonly djhandwrite_export_svg: (a: number) => [number, number];
    readonly djhandwrite_new: () => number;
    readonly djhandwrite_reset: (a: number) => void;
    readonly djhandwrite_set_config: (a: number, b: any) => void;
    readonly djhandwrite_set_config_pen_color: (a: number, b: number, c: number) => void;
    readonly djhandwrite_set_config_pen_width: (a: number, b: number) => void;
    readonly djhandwrite_stroke_count: (a: number) => number;
    readonly djhandwrite_w_insert_point: (a: number, b: number, c: number) => number;
    readonly djhandwrite_z_end: (a: number, b: number, c: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
