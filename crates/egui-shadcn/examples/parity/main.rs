//! Deterministic shadcn/ui parity gallery for `egui-shadcn`.
//!
//! This example renders a fixed page of components in the light `neutral`
//! theme. It is the "Rust side" of the screenshots in `docs/parity/`.
//!
//! Regenerate the egui screenshot with:
//!
//! ```sh
//! cargo run -p egui-shadcn --example parity -- --screenshot parity.png
//! ```
//!
//! The matching shadcn/ui reference lives in
//! `crates/egui-shadcn/docs/parity/reference.html`.

use eframe::{App, Frame, egui};
use egui::{FontData, FontDefinitions, FontFamily, FontId, RichText, Vec2, vec2};
use egui_shadcn::tokens::{ColorPalette, ShadcnBaseColor};
use egui_shadcn::{
    BadgeProps, BadgeVariant, CardProps, ControlSize, ControlVariant, Input, Label, SeparatorProps,
    TabItem, TabsProps, TabsVariant, Textarea, TextareaResize, Theme, badge, button, card,
    checkbox, separator, switch, tabs,
};
use lucide_icons::{Icon, LUCIDE_FONT_BYTES};

fn main() -> eframe::Result<()> {
    env_logger::init();

    let screenshot = screenshot_path();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 810.0])
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "shadcn/ui parity gallery",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_pixels_per_point(1.0);
            Ok(Box::new(GalleryApp::new(screenshot)))
        }),
    )
}

fn screenshot_path() -> Option<std::path::PathBuf> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--screenshot" {
            return args.next().map(std::path::PathBuf::from);
        }
    }
    None
}

struct GalleryState {
    email: String,
    bio: String,
    terms: bool,
    notifications: bool,
    tab: String,
}

impl Default for GalleryState {
    fn default() -> Self {
        Self {
            email: String::new(),
            bio: String::new(),
            terms: true,
            notifications: false,
            tab: "account".to_string(),
        }
    }
}

struct GalleryApp {
    theme: Theme,
    state: GalleryState,
    screenshot: Option<std::path::PathBuf>,
    frames: u32,
    saved: bool,
}

impl GalleryApp {
    fn new(screenshot: Option<std::path::PathBuf>) -> Self {
        Self {
            theme: Theme::new(ColorPalette::shadcn_light(ShadcnBaseColor::Neutral)),
            state: GalleryState::default(),
            screenshot,
            frames: 0,
            saved: false,
        }
    }
}

impl App for GalleryApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut Frame) {
        install_fonts(ctx);

        ctx.style_mut(|style| {
            style.animation_time = 0.0;
            style.visuals.override_text_color = Some(self.theme.palette.foreground);
            style.visuals.selection.bg_fill = self.theme.palette.primary;
            style.visuals.selection.stroke =
                egui::Stroke::new(1.0_f32, self.theme.palette.primary_foreground);
        });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(self.theme.palette.background)
                    .inner_margin(egui::Margin::symmetric(40, 32)),
            )
            .show(ctx, |ui| {
                ui.set_width(820.0);
                gallery(ui, &self.theme, &mut self.state);
            });

        if let Some(path) = &self.screenshot {
            if !self.saved {
                self.frames += 1;
                if self.frames == 6 {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
                }
            }

            let shot = ctx.input(|input| {
                input.events.iter().find_map(|event| match event {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });

            if let Some(image) = shot {
                let [width, height] = image.size;
                let mut rgba = Vec::with_capacity(width * height * 4);
                for pixel in &image.pixels {
                    rgba.extend_from_slice(&pixel.to_array());
                }
                image::save_buffer(
                    path,
                    &rgba,
                    width as u32,
                    height as u32,
                    image::ColorType::Rgba8,
                )
                .expect("write parity screenshot");
                self.saved = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }

            ctx.request_repaint();
        }
    }
}

fn install_fonts(ctx: &egui::Context) {
    let installed = egui::Id::new("parity-fonts-installed");
    if ctx.data(|data| data.get_temp::<bool>(installed).unwrap_or(false)) {
        return;
    }

    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "geist".into(),
        FontData::from_static(shadcn_common::fonts::GEIST_REGULAR).into(),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "geist".into());

    fonts.font_data.insert(
        "lucide".into(),
        FontData::from_static(LUCIDE_FONT_BYTES).into(),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .push("lucide".into());

    ctx.set_fonts(fonts);
    ctx.data_mut(|data| data.insert_temp(installed, true));
}

fn gallery(ui: &mut egui::Ui, theme: &Theme, state: &mut GalleryState) {
    ui.spacing_mut().item_spacing = Vec2::ZERO;

    ui.label(
        RichText::new("shadcn/ui parity gallery")
            .size(24.0)
            .strong()
            .color(theme.palette.foreground),
    );
    ui.add_space(4.0);
    ui.label(
        RichText::new("egui-shadcn · shadcn/ui new-york-v4 · neutral · light")
            .size(13.0)
            .color(theme.palette.muted_foreground),
    );
    ui.add_space(20.0);

    ui.horizontal_top(|columns| {
        columns.spacing_mut().item_spacing.x = 40.0;

        columns.vertical(|left| {
            left.set_width(380.0);
            left.spacing_mut().item_spacing = Vec2::ZERO;
            left_column(left, theme, state);
        });

        columns.vertical(|right| {
            right.set_width(380.0);
            right.spacing_mut().item_spacing = Vec2::ZERO;
            right_column(right, theme, state);
        });
    });

    ui.add_space(16.0);
    let _ = separator(
        ui,
        theme,
        SeparatorProps::default().color(theme.palette.border),
    );
    ui.add_space(10.0);
    ui.label(
        RichText::new("Components rendered with default egui-shadcn props.")
            .size(12.0)
            .color(theme.palette.muted_foreground),
    );
}

fn left_column(ui: &mut egui::Ui, theme: &Theme, state: &mut GalleryState) {
    section(ui, "Button", |ui| {
        ui.horizontal(|row| {
            row.spacing_mut().item_spacing.x = 8.0;
            let _ = button(
                row,
                theme,
                "Button",
                ControlVariant::Primary,
                ControlSize::Md,
                true,
            );
            let _ = button(
                row,
                theme,
                "Secondary",
                ControlVariant::Secondary,
                ControlSize::Md,
                true,
            );
            let _ = button(
                row,
                theme,
                "Outline",
                ControlVariant::Outline,
                ControlSize::Md,
                true,
            );
        });
        ui.add_space(8.0);
        ui.horizontal(|row| {
            row.spacing_mut().item_spacing.x = 8.0;
            let _ = button(
                row,
                theme,
                "Ghost",
                ControlVariant::Ghost,
                ControlSize::Md,
                true,
            );
            let _ = button(
                row,
                theme,
                "Destructive",
                ControlVariant::Destructive,
                ControlSize::Md,
                true,
            );
            let _ = button(
                row,
                theme,
                "Link",
                ControlVariant::Link,
                ControlSize::Md,
                true,
            );
        });
        ui.add_space(8.0);
        ui.horizontal(|row| {
            row.spacing_mut().item_spacing.x = 8.0;
            let _ = button(
                row,
                theme,
                "Small",
                ControlVariant::Outline,
                ControlSize::Sm,
                true,
            );
            let _ = button(
                row,
                theme,
                "Default",
                ControlVariant::Outline,
                ControlSize::Md,
                true,
            );
            let _ = button(
                row,
                theme,
                "Large",
                ControlVariant::Outline,
                ControlSize::Lg,
                true,
            );
            let icon = RichText::new(Icon::ArrowUpRight.unicode().to_string())
                .font(FontId::proportional(16.0));
            let _ = button(
                row,
                theme,
                icon,
                ControlVariant::Outline,
                ControlSize::Icon,
                true,
            );
        });
    });

    section(ui, "Badge", |ui| {
        ui.horizontal_wrapped(|row| {
            row.spacing_mut().item_spacing = vec2(8.0, 8.0);
            let _ = badge(row, theme, BadgeProps::new("Default"));
            let _ = badge(
                row,
                theme,
                BadgeProps::new("Secondary").variant(BadgeVariant::Secondary),
            );
            let _ = badge(
                row,
                theme,
                BadgeProps::new("Outline").variant(BadgeVariant::Outline),
            );
            let _ = badge(
                row,
                theme,
                BadgeProps::new("Destructive").variant(BadgeVariant::Destructive),
            );
        });
    });

    section(ui, "Input", |ui| {
        let _ = Input::new("parity-email")
            .placeholder("Email")
            .width(380.0)
            .show(ui, theme, &mut state.email);
        ui.add_space(8.0);
        let mut disabled_value = String::from("Disabled");
        let _ = Input::new("parity-email-disabled")
            .width(380.0)
            .enabled(false)
            .show(ui, theme, &mut disabled_value);
    });

    section(ui, "Textarea", |ui| {
        let _ = Textarea::new("parity-bio")
            .placeholder("Tell us about yourself")
            .width(380.0)
            .resize(TextareaResize::None)
            .show(ui, theme, &mut state.bio);
    });
}

fn right_column(ui: &mut egui::Ui, theme: &Theme, state: &mut GalleryState) {
    section(ui, "Checkbox", |ui| {
        ui.spacing_mut().item_spacing.y = 10.0;
        let _ = checkbox(
            ui,
            theme,
            &mut state.terms,
            "Accept terms and conditions",
            ControlVariant::Primary,
            ControlSize::Md,
            true,
        );
        let mut unchecked = false;
        let _ = checkbox(
            ui,
            theme,
            &mut unchecked,
            "Send me product updates",
            ControlVariant::Primary,
            ControlSize::Md,
            true,
        );
    });

    section(ui, "Switch", |ui| {
        ui.spacing_mut().item_spacing.y = 10.0;
        ui.horizontal(|row| {
            row.spacing_mut().item_spacing.x = 8.0;
            let _ = switch(
                row,
                theme,
                &mut state.notifications,
                "",
                ControlVariant::Primary,
                ControlSize::Md,
                true,
            );
            Label::new("Notifications").show(row, theme);
        });
        let mut enabled = true;
        ui.horizontal(|row| {
            row.spacing_mut().item_spacing.x = 8.0;
            let _ = switch(
                row,
                theme,
                &mut enabled,
                "",
                ControlVariant::Primary,
                ControlSize::Md,
                true,
            );
            Label::new("Airplane mode").show(row, theme);
        });
    });

    section(ui, "Tabs", |ui| {
        let items = [
            TabItem::new("account", "Account"),
            TabItem::new("password", "Password"),
        ];
        let _ = tabs(
            ui,
            theme,
            TabsProps::new(ui.make_persistent_id("parity-tabs"), &items, &mut state.tab)
                .variant(TabsVariant::Soft)
                .scrollable(false),
            |content_ui, active| {
                let description = if active.id == "password" {
                    "Change your password here."
                } else {
                    "Update your account settings."
                };
                content_ui.label(
                    RichText::new(description)
                        .size(14.0)
                        .color(theme.palette.foreground),
                );
            },
        );
    });

    section(ui, "Card", |ui| {
        card(ui, theme, CardProps::default(), |body| {
            body.set_width(332.0);
            body.spacing_mut().item_spacing.y = 0.0;
            body.label(
                RichText::new("Create project")
                    .size(18.0)
                    .strong()
                    .color(theme.palette.card_foreground),
            );
            body.add_space(8.0);
            body.label(
                RichText::new("Deploy your new project in one-click.")
                    .size(14.0)
                    .color(theme.palette.muted_foreground),
            );
            body.add_space(24.0);
            Label::new("Name").show(body, theme);
            body.add_space(8.0);
            let mut name = String::from("shadcn-rs");
            let _ = Input::new("parity-project-name")
                .width(300.0)
                .show(body, theme, &mut name);
            body.add_space(16.0);
            let _ = button(
                body,
                theme,
                "Deploy",
                ControlVariant::Primary,
                ControlSize::Md,
                true,
            );
        });
    });
}

fn section(ui: &mut egui::Ui, title: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    ui.label(RichText::new(title).size(14.0).strong());
    ui.add_space(10.0);
    ui.vertical(|body| {
        body.spacing_mut().item_spacing = vec2(0.0, 0.0);
        add_contents(body);
    });
    ui.add_space(24.0);
}
