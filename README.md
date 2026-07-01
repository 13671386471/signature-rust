# @dj/handwrite-wasm (Rust Rewrite)

手写签名 WebAssembly 组件，使用 Rust + wasm-pack 重构。

## 功能

- 📝 手写笔迹采集与渲染
- 🎨 可配置画笔颜色与线宽
- 🧹 橡皮擦擦除
- 📄 SVG 格式导出
- 🏷️ 底稿水印文字
- ⚡ 高性能 WASM 渲染

## 构建

```bash
# 安装 wasm-pack
npm install -g wasm-pack

# 构建
wasm-pack build --target web

# 或构建用于 bundler (webpack/vite)
wasm-pack build --target bundler
```

## 使用

```javascript
import init, { DJHandWrite } from './pkg/handwrite_wasm.js';

// 初始化 WASM
await init();

// 创建实例
const handwrite = new DJHandWrite();

// 配置
handwrite.set_config({
  color: '#000000',
  pen_width: 0.5,
  canvas_width: 800,
  canvas_height: 400,
  water_text: '请在此处签名',
});

// 在 Canvas 上绘制手写
canvas.addEventListener('mousemove', (e) => {
  const rect = canvas.getBoundingClientRect();
  const x = e.clientX - rect.left;
  const y = e.clientY - rect.top;
  handwrite.w_insert_point(x, y);
  handwrite.draw(ctx);
});

// 抬笔
canvas.addEventListener('mouseup', () => {
  handwrite.reset();
});

// 导出 SVG
const svg = handwrite.export_svg();

// 擦除
handwrite.erase_storage(x, y, ctx);

// 清空
handwrite.clear();
```

## API

| 方法 | 说明 |
|------|------|
| `new DJHandWrite()` | 创建实例 |
| `set_config(config)` | 设置完整配置 |
| `set_config_pen_width(width)` | 设置笔宽 |
| `set_config_pen_color(color)` | 设置颜色 |
| `set_water_text(text)` | 设置水印文字 |
| `draw_water_text()` | 绘制水印 |
| `w_insert_point(x, y)` | 插入笔迹点 |
| `draw(ctx)` | 渲染笔迹 |
| `z_end(x, y)` | 结束笔迹段 |
| `reset()` | 重置当前笔迹 |
| `clear()` | 清空所有笔迹 |
| `erase_storage(x, y, ctx)` | 擦除 |
| `export_svg()` | 导出 SVG |

## 与原版对比

原版由 wasm-bindgen 自动生成的 JS 绑定约 696 行胶水代码。Rust 重构版：

- 核心逻辑 ~400 行 Rust 代码
- 类型安全，无隐式 any
- 无堆内存泄漏（自动 Drop）
- 更清晰的代码结构
- 生成的 WASM 体积更小
```
handwrite-wasm-rs/
├── Cargo.toml              # Rust 项目配置
├── LICENSE                 # MIT License
├── README.md               # 使用文档
├── src/
│   └── lib.rs              # 核心源码 (~460 行)
└── pkg/                    # wasm-pack 构建产物
    ├── handwrite_wasm.js        # JS 绑定 (18 KB)
    ├── handwrite_wasm.d.ts      # TypeScript 声明
    ├── handwrite_wasm_bg.wasm   # WASM 二进制 (56 KB)
    └── package.json             # npm 包元数据
```
```
cd handwrite-wasm-rs
npx wasm-pack build --target web     # 构建
npx wasm-pack build --target bundler # 或用于 webpack/vite
```

target/ 是 Rust/Cargo 的编译输出目录，类似于 Node.js 项目中的 node_modules/ 或 Webpack 项目的 dist/。

在 handwrite-wasm-rs 项目中：

目录	作用	是否保留
target/	Cargo 编译中间产物（依赖编译缓存、中间 .rlib、调试信息等）	❌ 可删除，cargo clean 即可清空
pkg/	wasm-pack 最终可分发产物（.wasm + .js + .d.ts + package.json）	✅ 这是真正的输出，需要保留
两者关系：

src/lib.rs  ──cargo──▶  target/wasm32-unknown-unknown/release/*.wasm
                              │
                              ▼ (wasm-pack 包装)
                        pkg/handwrite_wasm_bg.wasm
                        pkg/handwrite_wasm.js
                        pkg/handwrite_wasm.d.ts
                        pkg/package.json
target/ 体积通常很大（几百 MB）但都是编译缓存，实际使用时只需关注 pkg/ 目录中的 4 个文件即可。