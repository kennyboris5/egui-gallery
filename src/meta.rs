// 悬停参数信息来源：egui / eframe / egui_extras / egui_plot 0.38.x 官方 API。
// 检索了官方 egui web demo 与中文教程：demo 无逐控件参数悬停与缓动对照，
// 本程序按官方 API 编写展示层，便于与 iced 版本横向评估。

pub const BUTTON: &str = "Button\nui.button(label) / Button::new(text)\n.fill(color).stroke(stroke).corner_radius(r)\nselected: bool\nresponse.clicked() -> bool";

pub const RESPONSE: &str = "Response\nui.allocate_response(size, sense)\n.on_hover_ui(|ui| ...)\n.on_hover_text(text)\n.clicked() / hovered() / dragged()";

pub const SPINNER: &str = "Spinner\nSpinner::new().size(px).color(color)\n内置持续旋转动画，自动请求重绘";

pub const HYPERLINK: &str = "Hyperlink\nui.hyperlink(url) / ui.hyperlink_to(text, url)\nurl: impl Into<String>\ntext: impl Into<WidgetText>\nmenu::menu_button(ui, title, |ui| ...)";

pub const TEXT_EDIT: &str = "TextEdit\nTextEdit::singleline(buf).hint_text(text)\nTextEdit::multiline(buf).code_editor()\n.password(bool).char_limit(n).desired_rows(n)\nbuf: &mut dyn TextBuffer";

pub const DRAG_VALUE: &str = "DragValue\nDragValue::new(&mut value).speed(f64)\n.range(range).prefix(s).suffix(s)\nmin_decimals(n) / max_decimals(n)\n支持拖拽与键盘微调";

pub const CHECKBOX: &str = "Checkbox\nui.checkbox(&mut bool, label)\nCheckbox::new(&mut bool, label)\n.indicator_size(px)\n即时模式直接绑定状态引用";

pub const RADIO: &str = "RadioButton\nui.radio_value(&mut selected, value, label)\nui.selectable_value(&mut selected, value, label)\nselected: &mut T\nvalue: T";

pub const TOGGLE: &str = "Toggle\nui.toggle_value(&mut bool, label)\nselected: &mut bool\nlabel: impl Into<WidgetText>";

pub const COMBO_BOX: &str = "ComboBox\nComboBox::from_label(label)\n.selected_text(text).width(px)\n.show_ui(ui, |ui| ...)\n常驻内存展开状态由 egui::Memory 管理";

pub const COLOR_PICKER: &str = "color_edit_button_srgb\ncolor_picker::color_edit_button_srgb(&mut [u8; 3])\n支持 HSV 色环、拾色器与 RGB 输入";

pub const SLIDER: &str = "Slider\nSlider::new(&mut value, range)\n.text(s).step_by(f64).logarithmic(bool)\n.vertical().trailing_fill(bool)\nNum: emath::Numeric";

pub const RANGE_SLIDER: &str = "RangeSlider\nRangeSlider::new(&mut min, &mut max, range)\n.orientation(Axis).trailing_fill(bool)\n双端区间选择";

pub const PROGRESS_BAR: &str = "ProgressBar\nProgressBar::new(fraction)\n.desired_width(px).desired_height(px)\n.fill(color).text(s).show_percentage()\n.animate(bool) 内置流光动画";

pub const ANIMATION: &str = "Context 动画 API\nctx.animate_bool_with_time_and_easing(id, target, secs, fn)\nctx.animate_value_with_time(id, target, secs)\nctx.request_repaint()\nemath::easing::Easing 共 22 种曲线\nEasing::apply(t: f32) -> f32";

pub const PAINTER: &str = "Painter\nui.painter()\n.circle(center, r, fill, stroke)\n.line(points, stroke)\n.text(pos, align, text, font, color)\n.rect_filled(rect, radius, color)\n.path(PathShape) / bezier_curve";

pub const PLOT: &str = "egui_plot::Plot\nPlot::new(name).legend(Legend::default())\n.show(ui, |plot_ui| { plot_ui.line(Line::new(points)) })\nLine / Points / BarChart / HLine / VLine\n支持缩放与平移";

pub const SCROLL_AREA: &str = "ScrollArea\nScrollArea::vertical().max_height(px)\n.auto_shrink(bool).animated(bool)\n.show(ui, |ui| ...)\n内置滚动物理与动量";

pub const GRID: &str = "Grid\nui.grid(|ui| ...)\n.columns(n).spacing(Vec2).striped(bool)\n按列对齐的即时模式网格";

pub const STRIP: &str = "egui_extras::Strip\nStrip::new().strip_color1(c).strip_color2(c)\n.columns(Column::exact(px), ...)\n.row(|row| { row.cell(ui, |ui| ...) })";

pub const TABLE: &str = "egui_extras::TableBuilder\nTableBuilder::new(ui).striped(true)\n.column(Column::auto(), |header, body| ...)\n.body(|mut row| { row.cells(|ui| ...) })";

pub const RESIZE: &str = "egui::Resize\nResize::default().default_size(vec2)\n.min_width(px).resizable(bool)\n.show(ui, |ui| ...)\n可拖拽调整的子区域";

pub const WINDOW: &str = "egui::Window\nWindow::new(title).open(&mut bool)\n.default_size(vec2).resizable(bool)\n.show(ctx, |ui| ...)\n浮动子窗口，位置由 Memory 持久化";

pub const RICH_TEXT: &str = "RichText\nRichText::new(text).size(px).color(c)\n.strong().italics().underline()\nui.label(WidgetText::from_markdown(text))\n支持轻量 Markdown 标记";

pub const FRAME: &str = "egui::Frame\nFrame::group(style).fill(color)\n.stroke(stroke).corner_radius(r)\n.inner_margin(margin).shadow(shadow)\n.show(ui, |ui| ...)";

pub const COLLAPSING: &str = "CollapsingHeader\nui.collapsing(title, |ui| ...)\n.default_open(bool)\n内置展开收起过渡动画";

pub const IMAGE: &str = "Image\nui.image((texture_id, size))\nctx.load_texture(name, ColorImage, opts)\nColorImage::new([w, h], Color32)\n程序化生成纹理并显示";
