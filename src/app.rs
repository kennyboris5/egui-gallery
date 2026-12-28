use eframe::egui;

pub const SECTIONS: [Section; 8] = [
    Section::Animation,
    Section::Button,
    Section::Input,
    Section::Choice,
    Section::Range,
    Section::Plot,
    Section::Layout,
    Section::Display,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Animation,
    Button,
    Input,
    Choice,
    Range,
    Plot,
    Layout,
    Display,
}

impl Section {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Animation => "动画",
            Self::Button => "按钮",
            Self::Input => "输入",
            Self::Choice => "选择",
            Self::Range => "滑杆",
            Self::Plot => "绘图",
            Self::Layout => "布局",
            Self::Display => "展示",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EasingChoice {
    Linear,
    QuadraticOut,
    CubicInOut,
    BackOut,
    BounceOut,
    ExponentialInOut,
}

impl EasingChoice {
    pub const ALL: [Self; 6] = [
        Self::Linear,
        Self::QuadraticOut,
        Self::CubicInOut,
        Self::BackOut,
        Self::BounceOut,
        Self::ExponentialInOut,
    ];

    pub const fn easing(self) -> egui::emath::easing::Easing {
        use egui::emath::easing::Easing;
        match self {
            Self::Linear => Easing::Linear,
            Self::QuadraticOut => Easing::QuadraticOut,
            Self::CubicInOut => Easing::CubicInOut,
            Self::BackOut => Easing::BackOut,
            Self::BounceOut => Easing::BounceOut,
            Self::ExponentialInOut => Easing::ExponentialInOut,
        }
    }

    pub const fn func(self) -> fn(f32) -> f32 {
        use egui::emath::easing;
        match self {
            Self::Linear => easing::linear,
            Self::QuadraticOut => easing::quadratic_out,
            Self::CubicInOut => easing::cubic_in_out,
            Self::BackOut => easing::back_out,
            Self::BounceOut => easing::bounce_out,
            Self::ExponentialInOut => easing::exponential_in_out,
        }
    }
}

impl std::fmt::Display for EasingChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Self::Linear => "Linear",
            Self::QuadraticOut => "QuadraticOut",
            Self::CubicInOut => "CubicInOut",
            Self::BackOut => "BackOut",
            Self::BounceOut => "BounceOut",
            Self::ExponentialInOut => "ExponentialInOut",
        };
        f.write_str(name)
    }
}

pub struct Gallery {
    pub section: Section,
    pub theme_pref: egui::ThemePreference,
    pub accent: egui::Color32,
    pub elapsed: f32,

    pub easing: EasingChoice,
    pub duration: f32,
    pub anim_target: f32,
    pub anim_from: f32,
    pub anim_start: f32,
    pub anim_active: bool,
    pub anim_value: f32,
    pub expand_on: bool,

    pub clicks: u32,
    pub mouse_events: u32,
    pub mouse_last: &'static str,
    pub mouse_inside: bool,

    pub input: String,
    pub password: bool,
    pub code: String,
    pub drag_value: f32,
    pub range_low: f32,
    pub range_high: f32,
    pub combo: String,

    pub checks: [bool; 3],
    pub radio: u8,
    pub toggles: [bool; 2],
    pub rgb: [u8; 3],

    pub slider: f32,
    pub log_slider: f32,
    pub progress: f32,

    pub wave_amp: f32,
    pub orbit_speed: f32,
    pub show_legend: bool,

    pub resize_size: egui::Vec2,
    pub sub_window_open: bool,
    pub menu_choice: String,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            section: Section::Animation,
            theme_pref: egui::ThemePreference::Dark,
            accent: egui::Color32::from_rgb(88, 166, 255),
            elapsed: 0.0,
            easing: EasingChoice::BounceOut,
            duration: 0.7,
            anim_target: 0.0,
            anim_from: 0.0,
            anim_start: 0.0,
            anim_active: false,
            anim_value: 0.0,
            expand_on: false,
            clicks: 0,
            mouse_events: 0,
            mouse_last: "",
            mouse_inside: false,
            input: "egui 0.38".to_owned(),
            password: false,
            code: "fn main() -> eframe::Result {\n    // immediate mode\n    Ok(())\n}\n".to_owned(),
            drag_value: 32.0,
            range_low: 20.0,
            range_high: 80.0,
            combo: "Dark".to_owned(),
            checks: [true, false, true],
            radio: 0,
            toggles: [true, false],
            rgb: [88, 166, 255],
            slider: 42.0,
            log_slider: 100.0,
            progress: 0.64,
            wave_amp: 28.0,
            orbit_speed: 1.0,
            show_legend: true,
            resize_size: egui::vec2(320.0, 100.0),
            sub_window_open: false,
            menu_choice: "Alpha".to_owned(),
        }
    }
}

impl eframe::App for Gallery {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = ctx.input(|i| i.time) as f32;
        self.elapsed = now;

        ctx.set_theme(self.theme_pref);
        ctx.style_mut_of(egui::Theme::Dark, |style| {
            style.visuals.selection.bg_fill = self.accent;
            style.visuals.widgets.active.bg_fill = self.accent.linear_multiply(0.45);
        });

        if self.anim_active {
            let t = ((now - self.anim_start) / self.duration.max(0.05)).clamp(0.0, 1.0);
            self.anim_value =
                self.anim_from + (self.anim_target - self.anim_from) * self.easing.easing().apply(t);
            if t >= 1.0 {
                self.anim_active = false;
                self.anim_value = self.anim_target;
            }
            ctx.request_repaint();
        }

        if matches!(self.section, Section::Animation | Section::Plot) {
            ctx.request_repaint();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.load_font(&ctx);

        egui::Panel::top("top").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("egui 组件能力");
                ui.separator();
                ui.label("主题");
                egui::ComboBox::from_id_salt("theme")
                    .selected_text(match self.theme_pref {
                        egui::ThemePreference::Dark => "Dark",
                        egui::ThemePreference::Light => "Light",
                        egui::ThemePreference::System => "System",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.theme_pref, egui::ThemePreference::Dark, "Dark");
                        ui.selectable_value(&mut self.theme_pref, egui::ThemePreference::Light, "Light");
                        ui.selectable_value(&mut self.theme_pref, egui::ThemePreference::System, "System");
                    });
                ui.label("强调色");
                egui::color_picker::color_edit_button_srgba(
                    ui,
                    &mut self.accent,
                    egui::color_picker::Alpha::Opaque,
                )
                .on_hover_text("accent: Color32");
            });
        });

        egui::Panel::left("nav")
            .exact_size(140.0)
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    for section in SECTIONS {
                        let selected = self.section == section;
                        if ui
                            .selectable_label(selected, section.name())
                            .clicked()
                        {
                            self.section = section;
                        }
                    }
                });
            });

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading(self.section.name());
            ui.add_space(8.0);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    crate::views::section(ui, self);
                    ui.add_space(20.0);
                });
        });
    }
}

impl Gallery {
    fn load_font(&self, ctx: &egui::Context) {
        use egui::{FontData, FontInsert, FontPriority, InsertFontFamily};

        if std::path::Path::new("C:/Windows/Fonts/Deng.ttf").exists() {
            if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/Deng.ttf") {
                ctx.add_font(FontInsert::new(
                    "DengXian",
                    FontData::from_owned(bytes),
                    vec![InsertFontFamily {
                        family: egui::FontFamily::Proportional,
                        priority: FontPriority::Highest,
                    }],
                ));
            }
        }
    }

    pub fn play(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time) as f32;
        self.anim_from = self.anim_value;
        self.anim_target = if self.anim_target > 0.5 { 0.0 } else { 1.0 };
        self.anim_start = now;
        self.anim_active = true;
        ctx.request_repaint();
    }
}
