use eframe::egui;

use crate::app::{EasingChoice, Gallery, Section};
use crate::meta;

pub fn section(ui: &mut egui::Ui, app: &mut Gallery) {
    match app.section {
        Section::Animation => animation(ui, app),
        Section::Button => button(ui, app),
        Section::Input => input(ui, app),
        Section::Choice => choice(ui, app),
        Section::Range => range(ui, app),
        Section::Plot => plot(ui, app),
        Section::Layout => layout(ui, app),
        Section::Display => display(ui, app),
    }
}

fn tile(
    ui: &mut egui::Ui,
    title: &'static str,
    params: &'static str,
    add: impl FnOnce(&mut egui::Ui),
) {
    let frame = egui::Frame::group(ui.style())
        .corner_radius(8.0)
        .inner_margin(egui::Margin::same(12));

    let response = frame
        .show(ui, |ui| {
            ui.label(egui::RichText::new(title).size(15.0).strong());
            ui.add_space(8.0);
            add(ui);
        })
        .response;

    response.on_hover_ui(|ui| {
        ui.set_max_width(460.0);
        ui.label(egui::RichText::new(title).size(15.0).strong());
        ui.add_space(4.0);
        ui.label(egui::RichText::new(params).size(12.0).monospace());
    });
}

fn two_columns(
    ui: &mut egui::Ui,
    app: &mut Gallery,
    left: impl FnOnce(&mut egui::Ui, &mut Gallery),
    right: impl FnOnce(&mut egui::Ui, &mut Gallery),
) {
    ui.columns(2, |columns| {
        let (l, r) = columns.split_at_mut(1);
        left(&mut l[0], app);
        right(&mut r[0], app);
    });
    ui.add_space(14.0);
}

fn animation(ui: &mut egui::Ui, app: &mut Gallery) {
    two_columns(
        ui,
        app,
        |ui, app| {
            tile(ui, "Context 动画", meta::ANIMATION, |ui| {
                ui.horizontal(|ui| {
                    egui::ComboBox::from_label("Easing")
                        .selected_text(app.easing.to_string())
                        .show_ui(ui, |ui| {
                            for choice in EasingChoice::ALL {
                                ui.selectable_value(&mut app.easing, choice, choice.to_string());
                            }
                        });
                    ui.add_space(12.0);
                    ui.add(
                        egui::Slider::new(&mut app.duration, 0.15..=2.0)
                            .text("秒")
                            .suffix(" s"),
                    );
                });
                ui.add_space(8.0);
                if ui.button("播放").clicked() {
                    app.play(ui.ctx());
                }
                ui.add_space(10.0);
                ui.add(
                    egui::ProgressBar::new(app.anim_value)
                        .desired_height(12.0)
                        .show_percentage(),
                );
                ui.add_space(10.0);

                let track = ui
                    .allocate_space(egui::vec2(ui.available_width(), 20.0))
                    .1;
                let x = track.left() + 10.0 + app.anim_value * (track.width() - 20.0);
                ui.painter().circle_filled(
                    egui::pos2(x, track.center().y),
                    9.0,
                    app.accent,
                );
                ui.painter().line_segment(
                    [track.left_top(), track.right_top()],
                    ui.visuals().widgets.inactive.bg_stroke,
                );
                ui.add_space(10.0);

                let swatch = ui
                    .allocate_space(egui::vec2(ui.available_width(), 34.0))
                    .1;
                let base = app.accent;
                let end = egui::Color32::from_rgb(255, 150, 110);
                let color = egui::Color32::from_rgb(
                    lerp_u8(base.r(), end.r(), app.anim_value),
                    lerp_u8(base.g(), end.g(), app.anim_value),
                    lerp_u8(base.b(), end.b(), app.anim_value),
                );
                ui.painter().rect_filled(swatch, 8.0, color);
            });
        },
        |ui, app| {
            tile(ui, "emath::easing::Easing", meta::ANIMATION, |ui| {
                let breath = (app.elapsed * 2.0 * std::f32::consts::PI / 1.4).sin() * 0.5 + 0.5;
                let breath = app.easing.easing().apply(breath);
                let rect = ui
                    .allocate_space(egui::vec2(ui.available_width(), 82.0))
                    .1;
                let center = rect.center();
                ui.painter().circle_filled(center, 14.0 + breath * 22.0, app.accent);
                ui.painter().circle_stroke(
                    center,
                    42.0 + breath * 8.0,
                    egui::Stroke::new(1.5, app.accent.linear_multiply(0.7)),
                );

                let orbit = ui
                    .allocate_space(egui::vec2(ui.available_width(), 130.0))
                    .1;
                let center = orbit.center();
                let base = orbit.width().min(orbit.height()) * 0.36;
                for i in 0..3 {
                    ui.painter().circle_stroke(
                        center,
                        base * (0.45 + i as f32 * 0.28),
                        egui::Stroke::new(1.0, ui.visuals().widgets.inactive.bg_stroke.color),
                    );
                }
                for i in 0..4 {
                    let radius = base * (0.45 + i as f32 * 0.28);
                    let angle = app.elapsed * app.orbit_speed * (0.9 + i as f32 * 0.35)
                        + i as f32 * 1.57;
                    let pos = center + egui::vec2(angle.cos() * radius, angle.sin() * radius);
                    let trail: Vec<egui::Pos2> = (0..12)
                        .map(|s| {
                            let a = angle - s as f32 * 0.05;
                            center + egui::vec2(a.cos() * radius, a.sin() * radius)
                        })
                        .collect();
                    ui.painter().add(egui::Shape::line(
                        trail,
                        egui::Stroke::new(2.5, app.accent.linear_multiply(0.7)),
                    ));
                    ui.painter().circle_filled(pos, 5.0, app.accent);
                }
            });
        },
    );

    two_columns(
        ui,
        app,
        |ui, app| {
            tile(ui, "Response::on_hover_ui", meta::RESPONSE, |ui| {
                let size = egui::vec2(ui.available_width(), 72.0);
                let response = ui.allocate_response(size, egui::Sense::hover());
                let factor = ui.ctx().animate_bool_with_time_and_easing(
                    egui::Id::unique("hover_gradient"),
                    response.hovered(),
                    0.32,
                    egui::emath::easing::cubic_out,
                );
                let base = ui.visuals().widgets.inactive.bg_fill;
                let color = blend(base, app.accent, factor);
                ui.painter()
                    .rect_filled(response.rect, 8.0, color);
                ui.painter().text(
                    response.rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "悬停渐变",
                    egui::FontId::proportional(15.0),
                    ui.visuals().text_color(),
                );
                ui.add_space(4.0);
                ui.label(format!("animate_bool: {:.2}", factor));
            });
        },
        |ui, app| {
            tile(ui, "animate_bool_with_time", meta::ANIMATION, |ui| {
                if ui.button("展开 / 收起").clicked() {
                    app.expand_on = !app.expand_on;
                }
                let factor = ui.ctx().animate_bool_with_time_and_easing(
                    egui::Id::unique("expand_panel"),
                    app.expand_on,
                    app.duration,
                    app.easing.func(),
                );
                let height = 12.0 + factor * 92.0;
                let rect = ui
                    .allocate_space(egui::vec2(ui.available_width(), height))
                    .1;
                ui.painter().rect_filled(
                    rect,
                    8.0,
                    blend(ui.visuals().widgets.inactive.bg_fill, app.accent, 0.35),
                );
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("{:.2}", factor),
                    egui::FontId::proportional(18.0),
                    ui.visuals().text_color(),
                );
            });
        },
    );
}

fn button(ui: &mut egui::Ui, app: &mut Gallery) {
    two_columns(
        ui,
        app,
        |ui, app| {
            tile(ui, "Button", meta::BUTTON, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let accent = app.accent;
                    let responses = [
                        ui.add(egui::Button::new("Primary").fill(accent)),
                        ui.add(egui::Button::new("Secondary").fill(
                            accent.linear_multiply(0.45),
                        )),
                        ui.add(
                            egui::Button::new("Success")
                                .fill(egui::Color32::from_rgb(46, 160, 100)),
                        ),
                        ui.add(
                            egui::Button::new("Danger")
                                .fill(egui::Color32::from_rgb(190, 66, 66)),
                        ),
                        ui.add_enabled(false, egui::Button::new("Disabled")),
                    ];
                    for r in responses {
                        if r.clicked() {
                            app.clicks += 1;
                        }
                    }
                });
                ui.add_space(8.0);
                ui.label(format!("clicked: {}", app.clicks));
            });
        },
        |ui, app| {
            tile(ui, "Response", meta::RESPONSE, |ui| {
                let r = ui.add_sized(
                    [ui.available_width(), 76.0],
                    egui::Button::new(app.mouse_last),
                );
                if r.clicked() {
                    app.mouse_events += 1;
                    app.mouse_last = "clicked";
                }
                if r.hovered() && !app.mouse_inside {
                    app.mouse_events += 1;
                    app.mouse_last = "on_hover";
                }
                app.mouse_inside = r.hovered();
                ui.label(format!("events: {}", app.mouse_events));
            });
        },
    );

    two_columns(
        ui,
        app,
        |ui, app| {
            tile(ui, "Spinner", meta::SPINNER, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Spinner::new().size(24.0).color(app.accent));
                    ui.add(egui::Spinner::new().size(34.0));
                    ui.add(egui::Spinner::new().size(44.0).color(egui::Color32::from_rgb(255, 190, 80)));
                });
            });
        },
        |ui, app| {
            tile(ui, "Hyperlink", meta::HYPERLINK, |ui| {
                ui.hyperlink_to("iced.rs", "https://iced.rs");
                ui.hyperlink_to("egui.rs", "https://www.egui.rs");
                ui.separator();
                ui.menu_button("menu::menu_button", |ui| {
                    for name in ["Alpha", "Beta", "Gamma"] {
                        if ui.button(name).clicked() {
                            app.menu_choice = name.to_owned();
                        }
                    }
                });
                ui.label(app.menu_choice.clone());
            });
        },
    );
}

fn input(ui: &mut egui::Ui, app: &mut Gallery) {
    two_columns(
        ui,
        app,
        |ui, app| {
            tile(ui, "TextEdit", meta::TEXT_EDIT, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.input)
                        .hint_text("输入内容")
                        .password(app.password),
                );
                ui.checkbox(&mut app.password, "password");
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::multiline(&mut app.code)
                        .code_editor()
                        .desired_rows(5)
                        .desired_width(f32::INFINITY),
                );
            });
        },
        |ui, app| {
            tile(ui, "DragValue", meta::DRAG_VALUE, |ui| {
                ui.add(
                    egui::DragValue::new(&mut app.drag_value)
                        .speed(1.0)
                        .range(0.0..=100.0)
                        .prefix("v = "),
                );
                ui.add_space(10.0);
                ui.label(format!("singleline: {}", app.input));
            });
        },
    );
}

fn choice(ui: &mut egui::Ui, app: &mut Gallery) {
    two_columns(
        ui,
        app,
        |ui, app| {
            tile(ui, "Checkbox", meta::CHECKBOX, |ui| {
                for i in 0..3 {
                    ui.checkbox(&mut app.checks[i], ["Enable", "Visible", "Locked"][i]);
                }
            });
            ui.add_space(8.0);
            tile(ui, "Toggle", meta::TOGGLE, |ui| {
                ui.toggle_value(&mut app.toggles[0], "Animation");
                ui.toggle_value(&mut app.toggles[1], "Compact");
            });
        },
        |ui, app| {
            tile(ui, "RadioButton", meta::RADIO, |ui| {
                for (i, name) in ["Alpha", "Beta", "Gamma", "Delta"].iter().enumerate() {
                    ui.radio_value(&mut app.radio, i as u8, *name);
                }
            });
            ui.add_space(8.0);
            tile(ui, "ComboBox", meta::COMBO_BOX, |ui| {
                egui::ComboBox::from_label("Level")
                    .selected_text(app.combo.clone())
                    .show_ui(ui, |ui| {
                        for name in ["Low", "Medium", "High", "Critical"] {
                            ui.selectable_value(&mut app.combo, name.to_owned(), name);
                        }
                    });
            });
        },
    );

    ui.add_space(14.0);
    two_columns(
        ui,
        app,
        |ui, app| {
            tile(ui, "color_edit_button_srgb", meta::COLOR_PICKER, |ui| {
                egui::color_picker::color_edit_button_srgb(ui, &mut app.rgb);
                ui.label(format!("RGB: {:?}", app.rgb));
            });
        },
        |ui, app| {
            tile(ui, "selectable_value", meta::RADIO, |ui| {
                for name in ["Default", "Compact", "Wide"] {
                    ui.selectable_value(&mut app.menu_choice, name.to_owned(), name);
                }
            });
        },
    );
}

fn range(ui: &mut egui::Ui, app: &mut Gallery) {
    two_columns(
        ui,
        app,
        |ui, app| {
            tile(ui, "Slider", meta::SLIDER, |ui| {
                ui.add(
                    egui::Slider::new(&mut app.slider, 0.0..=100.0)
                        .text("线性")
                        .suffix(" %"),
                );
                ui.add(
                    egui::Slider::new(&mut app.log_slider, 1.0..=10000.0)
                        .text("对数")
                        .logarithmic(true),
                );
            });
        },
        |ui, app| {
            tile(ui, "ProgressBar", meta::PROGRESS_BAR, |ui| {
                ui.add(
                    egui::ProgressBar::new(app.progress)
                        .desired_height(14.0)
                        .fill(app.accent)
                        .animate(true),
                );
                ui.add_space(8.0);
                ui.add(
                    egui::Slider::new(&mut app.progress, 0.0..=1.0).text("进度"),
                );
            });
        },
    );

    ui.add_space(14.0);
    two_columns(
        ui,
        app,
        |ui, app| {
            tile(ui, "RangeSlider", meta::RANGE_SLIDER, |ui| {
                ui.add(egui::RangeSlider::new(
                    &mut app.range_low,
                    &mut app.range_high,
                    0.0..=100.0,
                ));
                ui.label(format!("{:.0} .. {:.0}", app.range_low, app.range_high));
            });
        },
        |ui, app| {
            tile(ui, "Slider::vertical", meta::SLIDER, |ui| {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [24.0, 100.0],
                        egui::Slider::new(&mut app.slider, 0.0..=100.0)
                            .vertical()
                            .show_value(false),
                    );
                    ui.label(format!("{:.1}", app.slider));
                });
            });
        },
    );
}

fn plot(ui: &mut egui::Ui, app: &mut Gallery) {
    two_columns(
        ui,
        app,
        |ui, app| {
            tile(ui, "egui_plot::Plot", meta::PLOT, |ui| {
                ui.checkbox(&mut app.show_legend, "legend");
                let mut plot = egui_plot::Plot::new("animated_wave").height(220.0);
                if app.show_legend {
                    plot = plot.legend(egui_plot::Legend::default());
                }
                let accent = app.accent;
                let elapsed = app.elapsed;
                let wave_amp = app.wave_amp;
                plot.show(ui, |plot_ui| {
                    for (k, color) in [accent, egui::Color32::from_rgb(120, 220, 160), egui::Color32::from_rgb(255, 180, 100)]
                        .iter()
                        .enumerate()
                    {
                        let points: egui_plot::PlotPoints = (0..120)
                            .map(|i| {
                                let x = i as f64 * 0.1;
                                let y = (x * (0.7 + k as f64 * 0.3)
                                    + elapsed as f64 * 1.6
                                    + k as f64 * 1.4)
                                    .sin()
                                    * wave_amp as f64
                                    * (1.0 - k as f64 * 0.22);
                                [x, y]
                            })
                            .collect();
                        plot_ui.line(
                            egui_plot::Line::new(format!("Wave {}", k + 1), points)
                                .color(*color)
                                .width(2.0),
                        );
                    }
                    let bars: Vec<egui_plot::Bar> = (0..16)
                        .map(|i| {
                            let h = ((i as f32 * 0.6 + elapsed * 2.2).sin() + 1.0)
                                * 12.0;
                            egui_plot::Bar::new(i as f64, h as f64)
                        })
                        .collect();
                    plot_ui.bar_chart(egui_plot::BarChart::new("Bars", bars));
                });
                ui.add(
                    egui::Slider::new(&mut app.wave_amp, 4.0..=60.0).text("振幅"),
                );
            });
        },
        |ui, app| {
            tile(ui, "Painter", meta::PAINTER, |ui| {
                let rect = ui
                    .allocate_space(egui::vec2(ui.available_width(), 220.0))
                    .1;
                let painter = ui.painter();
                painter.rect_filled(rect, 8.0, ui.visuals().widgets.inactive.bg_fill);
                let center = rect.center();
                let r = rect.width().min(rect.height()) * 0.36;
                for i in 0..3 {
                    let radius = r * (0.45 + i as f32 * 0.28);
                    painter.circle_stroke(
                        center,
                        radius,
                        egui::Stroke::new(1.0, app.accent.linear_multiply(0.6)),
                    );
                }
                for i in 0..4 {
                    let radius = r * (0.45 + i as f32 * 0.28);
                    let a = app.elapsed * app.orbit_speed * (0.9 + i as f32 * 0.35)
                        + i as f32 * 1.57;
                    let p = center + egui::vec2(a.cos() * radius, a.sin() * radius);
                    painter.circle_filled(p, 5.5, app.accent);
                }
                ui.add(
                    egui::Slider::new(&mut app.orbit_speed, 0.1..=4.0)
                        .text("速度")
                        .step_by(0.1),
                );
            });
        },
    );
}

fn layout(ui: &mut egui::Ui, app: &mut Gallery) {
    two_columns(
        ui,
        app,
        |ui, _app| {
            tile(ui, "ScrollArea", meta::SCROLL_AREA, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(180.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for i in 1..=18 {
                            ui.label(format!("条目 {:02}", i));
                        }
                    });
            });
        },
        |ui, app| {
            tile(ui, "Resize", meta::RESIZE, |ui| {
                egui::Resize::default()
                    .default_size(app.resize_size)
                    .resizable(true)
                    .show(ui, |ui| {
                        ui.label(format!("{:.0} x {:.0}", app.resize_size.x, app.resize_size.y));
                        ui.label("拖拽右下角调整尺寸");
                    });
                app.resize_size = ui.available_size().min(egui::vec2(400.0, 140.0));
            });
        },
    );

    ui.add_space(14.0);
    two_columns(
        ui,
        app,
        |ui, _app| {
            tile(ui, "Grid", meta::GRID, |ui| {
                egui::Grid::new("demo_grid")
                    .num_columns(2)
                    .spacing([12.0, 8.0])
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("A");
                        ui.label("B");
                        ui.end_row();
                        ui.label("C");
                        ui.label("D");
                        ui.end_row();
                    });
            });
        },
        |ui, _app| {
            tile(ui, "Strip", meta::STRIP, |ui| {
                egui_extras::StripBuilder::new(ui)
                    .sizes(egui_extras::Size::exact(28.0), 3)
                    .clip(false)
                    .vertical(|mut strip| {
                        for i in 0..3 {
                            strip.cell(|ui| {
                                ui.label(format!("行 {}", i + 1));
                            });
                        }
                    });
            });
        },
    );

    ui.add_space(14.0);
    two_columns(
        ui,
        app,
        |ui, app| {
            tile(ui, "CollapsingHeader", meta::COLLAPSING, |ui| {
                ui.collapsing("展开内容", |ui| {
                    ui.label("内置展开过渡动画");
                    ui.checkbox(&mut app.show_legend, "选项");
                });
            });
        },
        |ui, app| {
            tile(ui, "Window", meta::WINDOW, |ui| {
                if ui.button("打开浮动窗口").clicked() {
                    app.sub_window_open = true;
                }
                egui::Window::new("浮动窗口")
                    .open(&mut app.sub_window_open)
                    .default_size([240.0, 140.0])
                    .resizable(true)
                    .show(ui.ctx(), |ui| {
                        ui.label("由 Memory 管理位置");
                        ui.add(egui::Slider::new(&mut app.slider, 0.0..=100.0));
                    });
            });
        },
    );
}

fn display(ui: &mut egui::Ui, app: &mut Gallery) {
    two_columns(
        ui,
        app,
        |ui, _app| {
            tile(ui, "TableBuilder", meta::TABLE, |ui| {
                egui_extras::TableBuilder::new(ui)
                    .striped(true)
                    .columns(egui_extras::Column::auto(), 4)
                    .header(24.0, |mut row| {
                        for h in ["名称", "分类", "版本", "许可"] {
                            row.col(|ui| {
                                ui.label(egui::RichText::new(h).strong());
                            });
                        }
                    })
                    .body(|mut body| {
                        let rows: [[&str; 4]; 4] = [
                            ["egui", "GUI", "0.38.1", "MIT OR Apache-2.0"],
                            ["eframe", "框架", "0.38.1", "MIT OR Apache-2.0"],
                            ["egui_extras", "扩展", "0.38.1", "MIT OR Apache-2.0"],
                            ["egui_plot", "绘图", "0.39.0", "MIT OR Apache-2.0"],
                        ];
                        for row_data in rows {
                            body.row(22.0, |mut row| {
                                for cell in row_data {
                                    row.col(|ui| {
                                        ui.label(cell);
                                    });
                                }
                            });
                        }
                    });
            });
        },
        |ui, app| {
            tile(ui, "RichText", meta::RICH_TEXT, |ui| {
                ui.label(egui::RichText::new("egui 0.38").size(24.0).color(app.accent).strong());
                ui.label("**即时模式** _无控件树_ `每帧重建`");
                ui.hyperlink_to("官方文档", "https://docs.rs/egui");
            });
        },
    );

    ui.add_space(14.0);
    two_columns(
        ui,
        app,
        |ui, app| {
            tile(ui, "Frame", meta::FRAME, |ui| {
                let frame = egui::Frame::group(ui.style())
                    .fill(app.accent.linear_multiply(0.25))
                    .corner_radius(10.0)
                    .inner_margin(12.0);
                frame.show(ui, |ui| {
                    ui.label("fill + corner_radius + inner_margin");
                });
            });
        },
        |ui, app| {
            tile(ui, "Image", meta::IMAGE, |ui| {
                let size = [96, 96];
                let mut pixels = vec![egui::Color32::TRANSPARENT; size[0] * size[1]];
                let accent = app.accent;
                for y in 0..size[1] {
                    for x in 0..size[0] {
                        let dx = x as f32 - 48.0;
                        let dy = y as f32 - 48.0;
                        let r = (dx * dx + dy * dy).sqrt();
                        if r < 40.0 {
                            let t = r / 40.0;
                            pixels[y * size[0] + x] = egui::Color32::from_rgb(
                                lerp_u8(accent.r(), 255, t),
                                lerp_u8(accent.g(), 190, t),
                                lerp_u8(accent.b(), 120, t),
                            );
                        }
                    }
                }
                let texture = ui.ctx().load_texture(
                    "procedural",
                    egui::ColorImage::new(size, pixels),
                    egui::TextureOptions::LINEAR,
                );
                ui.add(egui::Image::new((texture.id(), egui::vec2(96.0, 96.0))));
            });
        },
    );
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t.clamp(0.0, 1.0)) as u8
}

fn blend(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    egui::Color32::from_rgb(
        lerp_u8(a.r(), b.r(), t),
        lerp_u8(a.g(), b.g(), t),
        lerp_u8(a.b(), b.b(), t),
    )
}
