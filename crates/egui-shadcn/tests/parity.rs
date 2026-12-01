//! Visual-value regression tests for the shadcn/ui v4 parity audit.
//!
//! Reference: `new-york-v4` registry at
//! `shadcn-ui/ui@c1ead5c92572ce6e95dc7bb3221feaf2b3aa59a7`
//! (`apps/v4/registry/new-york-v4/ui/*.tsx`), light `neutral` theme with
//! `--radius: 0.625rem`.
//!
//! These assertions describe the *default size* of each audited component.
//! They are intentionally literal so a CSS drift shows up as a failing test.

use egui::vec2;
use egui_shadcn::button::ButtonSize;
use egui_shadcn::tokens::{DEFAULT_RADIUS, SwitchSize, checkbox_metrics, switch_metrics};
use egui_shadcn::{BadgeSize, CardSize, InputRadius, InputSize, TextareaRadius, TextareaSize};

#[test]
fn button_matches_new_york_v4() {
    // `rounded-md`, `text-sm`, `gap-2`; icons are always `size-4`.
    for size in [
        ButtonSize::Sm,
        ButtonSize::Default,
        ButtonSize::Lg,
        ButtonSize::Icon,
        ButtonSize::IconSm,
        ButtonSize::IconLg,
    ] {
        assert_eq!(size.font_size(), 14.0, "{size:?} should use text-sm (14px)");
        assert_eq!(
            size.rounding(),
            egui::CornerRadius::same(8),
            "{size:?} should use rounded-md (8px)"
        );
        assert_eq!(
            size.icon_size(),
            16.0,
            "{size:?} icons should be size-4 (16px)"
        );
    }

    // Size-specific horizontal padding: px-3 / px-4 / px-6.
    assert_eq!(ButtonSize::Sm.padding_x(), 12.0);
    assert_eq!(ButtonSize::Default.padding_x(), 16.0);
    assert_eq!(ButtonSize::Lg.padding_x(), 24.0);

    // Height: h-8 / h-9 / h-10; icon buttons are size-*.
    assert_eq!(ButtonSize::Sm.height(), 32.0);
    assert_eq!(ButtonSize::Default.height(), 36.0);
    assert_eq!(ButtonSize::Lg.height(), 40.0);

    assert_eq!(ButtonSize::Sm.gap(), 6.0);
    assert_eq!(ButtonSize::Default.gap(), 8.0);
    assert_eq!(ButtonSize::Lg.gap(), 8.0);
}

#[test]
fn badge_matches_new_york_v4() {
    // `text-xs px-2 py-0.5 rounded-full` — 12px font, 8px inline padding.
    let (font_size, padding) = BadgeSize::Size1.metrics();
    assert_eq!(font_size, 12.0);
    assert_eq!(padding, vec2(8.0, 1.0));
}

#[test]
fn input_matches_new_york_v4() {
    // `h-9 rounded-md px-3 py-1 md:text-sm`.
    assert_eq!(InputSize::Size2.height(), 36.0);
    assert_eq!(InputSize::Size2.padding(), vec2(12.0, 4.0));
    assert_eq!(InputSize::Size2.font_size(), 14.0);
    assert_eq!(
        InputRadius::Medium.corner_radius(),
        egui::CornerRadius::same(8)
    );
}

#[test]
fn textarea_matches_new_york_v4() {
    // `min-h-16 rounded-md px-3 py-2 md:text-sm`.
    assert_eq!(TextareaSize::Size2.min_height(), 64.0);
    assert_eq!(TextareaSize::Size2.padding(), vec2(12.0, 8.0));
    assert_eq!(TextareaSize::Size2.font_size(), 14.0);
    assert_eq!(
        TextareaRadius::Medium.corner_radius(),
        egui::CornerRadius::same(8)
    );
}

#[test]
fn card_matches_new_york_v4() {
    // `rounded-xl border py-6` + `px-6` header/content/footer.
    assert_eq!(CardSize::Size3.padding(), vec2(24.0, 24.0));
    assert_eq!(
        CardSize::Size3.rounding_with_scale(&DEFAULT_RADIUS),
        egui::CornerRadius::same(14)
    );
    assert_eq!(DEFAULT_RADIUS.r5, 14.0);
}

#[test]
fn checkbox_matches_new_york_v4() {
    // `size-4 rounded-[4px]`.
    let metrics = checkbox_metrics(egui_shadcn::ControlSize::Md);
    assert_eq!(metrics.track_size, vec2(16.0, 16.0));
}

#[test]
fn switch_matches_new_york_v4() {
    // Default: `h-[1.15rem] w-8` track with a `size-4` thumb.
    let metrics = switch_metrics(SwitchSize::Size2);
    assert_eq!(metrics.track_size, vec2(32.0, 18.4));
    assert_eq!(metrics.thumb_size, vec2(16.0, 16.0));

    // sm: `h-3.5 w-6` track with a `size-3` thumb.
    let metrics = switch_metrics(SwitchSize::Size1);
    assert_eq!(metrics.track_size, vec2(24.0, 14.0));
    assert_eq!(metrics.thumb_size, vec2(12.0, 12.0));
}
