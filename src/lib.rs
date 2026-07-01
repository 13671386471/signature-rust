use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

// ──────────────────────────────────────────
// Point: 表示一个笔迹坐标点
// ──────────────────────────────────────────
#[derive(Debug, Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }

    /// 计算与另一点之间的欧氏距离
    fn distance_to(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

// ──────────────────────────────────────────
// Stroke: 表示完整的一笔（从落笔到抬笔）
// ──────────────────────────────────────────
#[derive(Debug, Clone)]
struct Stroke {
    points: Vec<Point>,
}

impl Stroke {
    fn new() -> Self {
        Stroke { points: Vec::new() }
    }

    fn add_point(&mut self, x: f64, y: f64) {
        self.points.push(Point::new(x, y));
    }

    fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// 判断笔迹段是否与指定点"相交"（用于擦除判定）
    fn intersects_point(&self, px: f64, py: f64, threshold: f64) -> bool {
        let target = Point::new(px, py);

        // 检查是否有任意点靠近擦除点
        for point in &self.points {
            if point.distance_to(&target) < threshold {
                return true;
            }
        }
        // 也检查笔迹线段是否穿过擦除区域
        for window in self.points.windows(2) {
            if point_to_segment_distance(&target, &window[0], &window[1]) < threshold {
                return true;
            }
        }

        false
    }

    /// 获取包围盒
    #[allow(dead_code)]
    fn bounding_box(&self) -> Option<(f64, f64, f64, f64)> {
        if self.points.is_empty() {
            return None;
        }
        let mut min_x = f64::MAX;
        let mut min_y = f64::MAX;
        let mut max_x = f64::MIN;
        let mut max_y = f64::MIN;
        for p in &self.points {
            if p.x < min_x {
                min_x = p.x;
            }
            if p.y < min_y {
                min_y = p.y;
            }
            if p.x > max_x {
                max_x = p.x;
            }
            if p.y > max_y {
                max_y = p.y;
            }
        }
        Some((min_x, min_y, max_x, max_y))
    }
}

// ──────────────────────────────────────────
// 辅助几何函数
// ──────────────────────────────────────────

/// 计算点到线段的距离
fn point_to_segment_distance(p: &Point, a: &Point, b: &Point) -> f64 {
    let ab_x = b.x - a.x;
    let ab_y = b.y - a.y;
    let ap_x = p.x - a.x;
    let ap_y = p.y - a.y;

    let ab_len_sq = ab_x * ab_x + ab_y * ab_y;
    if ab_len_sq == 0.0 {
        // a 和 b 是同一点
        return p.distance_to(a);
    }

    // 投影参数 t，钳制到 [0, 1]
    let t = ((ap_x * ab_x + ap_y * ab_y) / ab_len_sq).clamp(0.0, 1.0);

    // 投影点
    let proj_x = a.x + t * ab_x;
    let proj_y = a.y + t * ab_y;

    let dx = p.x - proj_x;
    let dy = p.y - proj_y;
    (dx * dx + dy * dy).sqrt()
}

// ──────────────────────────────────────────
// DJHandWrite: 核心手写签名组件
// ──────────────────────────────────────────
#[wasm_bindgen]
pub struct DJHandWrite {
    /// 画笔颜色，例如 "#000000"
    pen_color: String,
    /// 画笔宽度，单位与 Canvas 一致
    pen_width: f64,
    /// 画布宽度
    canvas_width: f64,
    /// 画布高度
    canvas_height: f64,
    /// 所有已完成的笔迹段
    strokes: Vec<Stroke>,
    /// 当前正在绘制的笔迹段
    current_stroke: Option<Stroke>,
}

#[wasm_bindgen]
impl DJHandWrite {
    /// 创建一个新的手写组件实例
    #[wasm_bindgen(constructor)]
    pub fn new() -> DJHandWrite {
        DJHandWrite {
            pen_color: String::from("#000000"),
            pen_width: 0.5,
            canvas_width: 0.0,
            canvas_height: 0.0,
            strokes: Vec::new(),
            current_stroke: None,
        }
    }

    // ──────────────────────────────────────
    // 配置管理
    // ──────────────────────────────────────

    /// 设置完整配置
    ///
    /// config 是一个 JS 对象，支持以下字段:
    /// - color: string    画笔颜色 (CSS 颜色值，默认 "#000000")
    /// - pen_width: number 画笔线宽 (默认 0.5)
    /// - canvas_width: number 画布宽度
    /// - canvas_height: number 画布高度
    #[wasm_bindgen(js_name = set_config)]
    pub fn set_config(&mut self, config: JsValue) {
        if let Some(color) = get_optional_string(&config, "color") {
            self.pen_color = color;
        }
        if let Some(width) = get_optional_f64(&config, "pen_width") {
            self.pen_width = width;
        }
        if let Some(w) = get_optional_f64(&config, "canvas_width") {
            self.canvas_width = w;
        }
        if let Some(h) = get_optional_f64(&config, "canvas_height") {
            self.canvas_height = h;
        }
    }

    /// 单独设置画笔线宽
    #[wasm_bindgen(js_name = set_config_pen_width)]
    pub fn set_config_pen_width(&mut self, width: f64) {
        self.pen_width = width;
    }

    /// 单独设置画笔颜色
    #[wasm_bindgen(js_name = set_config_pen_color)]
    pub fn set_config_pen_color(&mut self, color: String) {
        self.pen_color = color;
    }

    // ──────────────────────────────────────
    // 笔迹点管理
    // ──────────────────────────────────────

    /// 向当前笔迹段插入一个点
    ///
    /// 返回当前笔迹段中已插入的点数
    #[wasm_bindgen(js_name = w_insert_point)]
    pub fn w_insert_point(&mut self, x: f64, y: f64) -> usize {
        if self.current_stroke.is_none() {
            self.current_stroke = Some(Stroke::new());
        }
        if let Some(ref mut stroke) = self.current_stroke {
            stroke.add_point(x, y);
            stroke.points.len()
        } else {
            0
        }
    }

    /// 结束当前笔迹段
    ///
    /// 将当前笔迹保存到笔迹列表，并开始一个新的笔迹段
    #[wasm_bindgen(js_name = z_end)]
    pub fn z_end(&mut self, x: f64, y: f64) {
        // 把当前笔迹中的最后一个点加入
        if let Some(ref mut stroke) = self.current_stroke {
            stroke.add_point(x, y);
        }
        self.finish_current_stroke();
    }

    /// 重置（结束当前笔迹段并准备新一段）
    #[wasm_bindgen]
    pub fn reset(&mut self) {
        self.finish_current_stroke();
    }

    /// 清空所有笔迹数据
    #[wasm_bindgen]
    pub fn clear(&mut self) {
        self.strokes.clear();
        self.current_stroke = None;
    }

    // ──────────────────────────────────────
    // 渲染
    // ──────────────────────────────────────

    /// 在给定的 Canvas 2D 上下文上渲染所有笔迹
    ///
    /// 此方法不执行 clearRect - 调用方应在调用此方法前清空画布
    #[wasm_bindgen]
    pub fn draw(&self, ctx: &CanvasRenderingContext2d) {
        self.render_strokes(ctx, &self.strokes);
        // 也渲染当前正在绘制的笔迹
        if let Some(ref stroke) = self.current_stroke {
            if !stroke.is_empty() {
                self.render_single_stroke(ctx, stroke);
            }
        }
    }

    /// 在背景画布上绘制底稿水印文字
    ///
    /// 会查找 DOM 中的 `.canvasIdBg` 或 `#bg-canvas` 元素，
    /// 在其上居中绘制传入的文字（灰色，24px sans-serif）
    #[wasm_bindgen(js_name = draw_water_text)]
    pub fn draw_water_text(&self, text: String) {
        let water_text = if text.is_empty() {
            "请在此处签名".to_string()
        } else {
            text
        };
        let window = match web_sys::window() {
            Some(w) => w,
            None => return,
        };
        let document = match window.document() {
            Some(d) => d,
            None => return,
        };

        // 查找背景画布元素 .canvasIdBg
        let bg_canvas = if let Some(el) = document.query_selector(".canvasIdBg").unwrap_or(None) {
            el
        } else if let Some(el) = document.get_element_by_id("bg-canvas") {
            el
        } else {
            // 找第一个 canvas 元素作为背景画布
            match document.query_selector("canvas") {
                Ok(Some(el)) => el,
                _ => return,
            }
        };

        let html_canvas: web_sys::HtmlCanvasElement = match bg_canvas.dyn_into() {
            Ok(c) => c,
            Err(_) => return,
        };

        let ctx: CanvasRenderingContext2d = match html_canvas
            .get_context("2d")
            .unwrap_or(None)
        {
            Some(context) => match context.dyn_into() {
                Ok(c) => c,
                Err(_) => return,
            },
            None => return,
        };

        // 设置文字样式
        ctx.set_font("24px sans-serif");
        ctx.set_fill_style_str("#cccccc");
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");

        let cw = html_canvas.width() as f64;
        let ch = html_canvas.height() as f64;

        // 在画布中央绘制水印文字
        let _ = ctx.fill_text(&water_text, cw / 2.0, ch / 2.0);
    }

    // ──────────────────────────────────────
    // 擦除
    // ──────────────────────────────────────

    /// 擦除指定位置附近的笔迹
    ///
    /// 会移除所有与 (x, y) 距离在阈值范围内的笔迹段，然后重新渲染剩余笔迹
    #[wasm_bindgen(js_name = erase_storage)]
    pub fn erase_storage(&mut self, x: f64, y: f64, ctx: &CanvasRenderingContext2d) {
        // 擦除阈值 - 大约 20 像素半径
        let erase_threshold: f64 = 20.0;

        // 标记哪些笔迹需要保留
        self.strokes.retain(|stroke| !stroke.intersects_point(x, y, erase_threshold));

        // 清空画布并重新渲染保留的笔迹
        ctx.clear_rect(0.0, 0.0, self.canvas_width, self.canvas_height);
        self.render_strokes(ctx, &self.strokes);
    }

    // ──────────────────────────────────────
    // SVG 导出
    // ──────────────────────────────────────

    /// 将所有手写笔迹导出为 SVG 字符串
    #[wasm_bindgen(js_name = export_svg)]
    pub fn export_svg(&self) -> String {
        let all_strokes: Vec<&Stroke> = self
            .strokes
            .iter()
            .chain(self.current_stroke.iter())
            .filter(|s| !s.is_empty())
            .collect();

        if all_strokes.is_empty() {
            return format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="0 0 {} {}"></svg>"#,
                self.canvas_width, self.canvas_height, self.canvas_width, self.canvas_height
            );
        }

        // 计算整个笔迹的包围盒，给 SVG 确定 viewBox
        let (min_x, min_y, max_x, max_y) = compute_bounding_box(&all_strokes);
        let padding = self.pen_width * 4.0;
        let vb_x = (min_x - padding).max(0.0);
        let vb_y = (min_y - padding).max(0.0);
        let vb_w = (max_x - min_x + padding * 2.0).min(self.canvas_width - vb_x);
        let vb_h = (max_y - min_y + padding * 2.0).min(self.canvas_height - vb_y);

        let mut svg = String::new();
        svg.push_str(&format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="{} {} {} {}">"#,
            self.canvas_width, self.canvas_height, vb_x, vb_y, vb_w, vb_h
        ));
        svg.push('\n');

        // 为每段笔迹生成 SVG path
        for stroke in &all_strokes {
            if stroke.points.len() < 2 {
                // 单个点 - 用一个小圆表示
                if let Some(p) = stroke.points.first() {
                    svg.push_str(&format!(
                        r#"  <circle cx="{}" cy="{}" r="{}" fill="{}" />"#,
                        p.x,
                        p.y,
                        self.pen_width / 2.0,
                        self.pen_color
                    ));
                    svg.push('\n');
                }
                continue;
            }

            // 构建 SVG path 的 d 属性
            let mut d = String::new();
            let first = &stroke.points[0];
            d.push_str(&format!("M {} {}", first.x, first.y));

            for point in &stroke.points[1..] {
                d.push_str(&format!(" L {} {}", point.x, point.y));
            }

            svg.push_str(&format!(
                r#"  <path d="{}" fill="none" stroke="{}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round" />"#,
                d, self.pen_color, self.pen_width
            ));
            svg.push('\n');
        }

        svg.push_str("</svg>");
        svg
    }

    // ──────────────────────────────────────
    // 辅助方法
    // ──────────────────────────────────────

    /// 获取总笔迹段数
    #[wasm_bindgen(js_name = stroke_count)]
    pub fn stroke_count(&self) -> usize {
        self.strokes.len()
    }

    /// 获取当前笔迹段中的点数
    #[wasm_bindgen(js_name = current_points_count)]
    pub fn current_points_count(&self) -> usize {
        self.current_stroke.as_ref().map_or(0, |s| s.points.len())
    }
}

// ──────────────────────────────────────────
// 内部实现方法
// ──────────────────────────────────────────

impl DJHandWrite {
    /// 将当前笔迹段归档到笔迹列表
    fn finish_current_stroke(&mut self) {
        if let Some(stroke) = self.current_stroke.take() {
            if !stroke.is_empty() {
                self.strokes.push(stroke);
            }
        }
        self.current_stroke = None;
    }

    /// 渲染多段笔迹到 Canvas
    fn render_strokes(&self, ctx: &CanvasRenderingContext2d, strokes: &[Stroke]) {
        // 配置画笔样式
        ctx.set_stroke_style_str(&self.pen_color);
        ctx.set_line_width(self.pen_width);
        ctx.set_line_cap("round");
        ctx.set_line_join("round");

        for stroke in strokes {
            self.render_single_stroke(ctx, stroke);
        }
    }

    /// 渲染单段笔迹
    fn render_single_stroke(&self, ctx: &CanvasRenderingContext2d, stroke: &Stroke) {
        if stroke.points.len() < 2 {
            // 只有一个点时画一个小圆
            if let Some(p) = stroke.points.first() {
                ctx.begin_path();
                let _ = ctx.arc(p.x, p.y, self.pen_width / 2.0, 0.0, std::f64::consts::TAU);
                ctx.set_fill_style_str(&self.pen_color);
                ctx.fill();
            }
            return;
        }

        ctx.begin_path();
        let first = &stroke.points[0];
        ctx.move_to(first.x, first.y);

        for point in &stroke.points[1..] {
            ctx.line_to(point.x, point.y);
        }

        ctx.stroke();
    }
}

// ──────────────────────────────────────────
// JS 值提取辅助函数
// ──────────────────────────────────────────

/// 从 JsValue 对象中获取可选的字符串属性
fn get_optional_string(obj: &JsValue, key: &str) -> Option<String> {
    js_sys::Reflect::get(obj, &JsValue::from_str(key))
        .ok()
        .and_then(|v| v.as_string())
}

/// 从 JsValue 对象中获取可选的 f64 属性
fn get_optional_f64(obj: &JsValue, key: &str) -> Option<f64> {
    js_sys::Reflect::get(obj, &JsValue::from_str(key))
        .ok()
        .and_then(|v| v.as_f64())
}

// ──────────────────────────────────────────
// SVG 辅助函数
// ──────────────────────────────────────────

/// 计算所有笔迹的包围盒
fn compute_bounding_box(strokes: &[&Stroke]) -> (f64, f64, f64, f64) {
    let mut min_x = f64::MAX;
    let mut min_y = f64::MAX;
    let mut max_x = f64::MIN;
    let mut max_y = f64::MIN;

    for stroke in strokes {
        for p in &stroke.points {
            if p.x < min_x {
                min_x = p.x;
            }
            if p.y < min_y {
                min_y = p.y;
            }
            if p.x > max_x {
                max_x = p.x;
            }
            if p.y > max_y {
                max_y = p.y;
            }
        }
    }

    (min_x, min_y, max_x, max_y)
}
