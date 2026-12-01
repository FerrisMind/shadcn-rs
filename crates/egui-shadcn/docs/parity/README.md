# shadcn/ui → egui-shadcn parity audit

This directory contains a value-level and visual comparison between
[shadcn/ui](https://github.com/shadcn-ui/ui) and `egui-shadcn`.

The audit is **reproducible**: the reference page uses the real `new-york-v4`
registry markup and CSS variables, and the Rust side is a checked-in example
(`crates/egui-shadcn/examples/parity`) that renders the same gallery with
default component props.

- Reference: [`shadcn-ui/ui@c1ead5c`](https://github.com/shadcn-ui/ui/tree/c1ead5c92572ce6e95dc7bb3221feaf2b3aa59a7) (2026-11-30)
- Registry: [`new-york-v4`](https://ui.shadcn.com/r/styles/new-york-v4/button.json)
- Base color: [`neutral`](https://ui.shadcn.com/r/colors/neutral.json)
- Radius: `--radius: 0.625rem` (`0.6× / 0.8× / 1× / 1.4×` scale)
- Viewport: 900 × 810 px, Geist, light mode, default sizes

> [!NOTE]
> This is not a pixel-diff. egui cannot select font weights (shadcn uses 500/600,
> egui renders 400), and shadows/anti-aliasing differ between the browser and the
> native renderer. The table below tracks values that can be matched 1:1:
> heights, paddings, radii, border widths, colors, and state styles.

## Before / after / reference

| shadcn/ui | egui-shadcn before | egui-shadcn after |
| --- | --- | --- |
| ![shadcn/ui reference](assets/reference.png) | ![before](assets/egui-before.png) | ![after](assets/egui-after.png) |

Click any per-component image for the full-size version.

### Button

![Button comparison](assets/compare-button.png)

| Value | shadcn/ui | Before | After |
| --- | --- | --- | --- |
| Height (`default` / `sm` / `lg`) | 36 / 32 / 40 | 36 / 32 / 40 | 36 / 32 / 40 |
| Radius | `rounded-md` = 8 | 8 | 8 |
| Text | `text-sm` = 14 | 13 / 14 / 15 | **14 / 14 / 14** |
| Gap | 8 / 6 / 8 | 8 / 6 / **12** | 8 / 6 / **8** |
| Icon | `size-4` = 16 | 14 / 16 / 18 | **16 / 16 / 16** |
| Padding X | 12 / 16 / 24 | 12 / 16 / 24 | 12 / 16 / 24 |

### Badge

![Badge comparison](assets/compare-badge.png)

| Value | shadcn/ui | Before | After |
| --- | --- | --- | --- |
| Radius | `rounded-full` | 16 | **pill** |
| Text | `text-xs` = 12 | 11 | **12** |
| Padding X | `px-2` = 8 | 6 | **8** |
| Rendered height | 22 | 24 | **22** |
| Solid border | transparent | same as fill | **transparent** |

The 1px vertical padding (instead of CSS `py-0.5`) compensates for egui's
tighter 12px line box so the rendered pill stays 22px tall.

### Input

![Input comparison](assets/compare-input.png)

| Value | shadcn/ui | Before | After |
| --- | --- | --- | --- |
| Height | `h-9` = 36 | 32 | **36** |
| Padding | `px-3 py-1` = 12 / 4 | 8 / 6 | **12 / 4** |
| Radius | `rounded-md` = 8 | 6 | **8** |
| Text | `md:text-sm` = 14 | 14 | 14 |
| Focus ring | 3px at 50% | 3px at 50% | 3px at 50% |

### Textarea

![Textarea comparison](assets/compare-textarea.png)

| Value | shadcn/ui | Before | After |
| --- | --- | --- | --- |
| Min height | `min-h-16` = 64 | 64 | 64 |
| Padding | `px-3 py-2` = 12 / 8 | 8 / 6 | **12 / 8** |
| Radius | `rounded-md` = 8 | 6 | **8** |
| Text | `md:text-sm` = 14 | 14 | 14 |

### Card

![Card comparison](assets/compare-card.png)

| Value | shadcn/ui | Before | After |
| --- | --- | --- | --- |
| Padding | `py-6` + `px-6` = 24 | 20 / 16 | **24 / 24** |
| Radius | `rounded-xl` = 14 | 12 | **14** |
| Border | 1px | 0.75px | **1px** |
| Shadow | `shadow-sm` | approximated | approximated |

### Checkbox

![Checkbox comparison](assets/compare-checkbox.png)

| Value | shadcn/ui | Before | After |
| --- | --- | --- | --- |
| Box | `size-4` = 16 | 16 (+1px outside border = 18) | **16** |
| Radius | `rounded-[4px]` | 4 | 4 |
| Unchecked fill | transparent, `border-input` | `input` fill | **transparent** |
| Checked fill | `bg-primary` | `secondary` by default | **`primary`** |
| Label gap | `gap-2` = 8 | 4.9 | **8** |

### Switch

![Switch comparison](assets/compare-switch.png)

| Value | shadcn/ui | Before | After |
| --- | --- | --- | --- |
| Track (default) | `w-8 h-[1.15rem]` = 32 × 18.4 | 35 × 20 | **32 × 18.4** |
| Thumb (default) | `size-4` = 16 | 18 | **16** |
| Track (`sm`) | `w-6 h-3.5` = 24 × 14 | 28 × 16 | **24 × 14** |
| Thumb (`sm`) | `size-3` = 12 | 14 | 12 |
| Border | transparent | 1px tinted | **transparent** |
| Thumb color | `bg-background` / dark `bg-foreground` | dark gray mix | **background / foreground** |

### Tabs

![Tabs comparison](assets/compare-tabs.png)

| Value | shadcn/ui | Before | After |
| --- | --- | --- | --- |
| List height | `h-9` = 36 | 36 | 36 |
| List radius | `rounded-lg` = 10 | 10 | 10 |
| Trigger radius | `rounded-md` = 8 | 8 | 8 |
| Trigger border | transparent | 1px gray | **transparent** |
| Active fill | `bg-background` | `background` | `background` |
| Idle text | `text-foreground/60` | `muted-foreground` | **`foreground/60`** |

### Label and separator

Both already matched `text-sm`/`leading-none` and 1px `bg-border` respectively;
no code changes were needed.

## Known gaps (not addressed here)

- **Font weight.** shadcn uses `font-medium`/`font-semibold`; egui's
  `RichText::strong()` only changes color. Matching this needs a weight-aware
  font abstraction (or bundling Medium/SemiBold and selecting a named family
  per role), which is a larger design change.
- **Shadows.** `shadow-xs` on outline buttons/inputs/checkboxes and `shadow-sm`
  on the active tab trigger are not implemented. The card has an approximate
  shadow.
- **Icon + text button padding.** shadcn adds `has-[>svg]:px-3` (12px) when a
  button contains an icon; the Rust button keeps its size padding.
- **Dark mode `dark:` opacity variants.** Only the light `neutral` theme was
  audited.
- **Radius scale.** The audited components use explicit shadcn radii, but the
  shared `RadiusScale` lower steps (`r1..r4`) still follow the crate's old
  values. Changing the whole scale would touch every overlay component and is
  better done as a separate audit.
- **Extra variants/sizes** (`BadgeSize::Size2/3`, `InputSize::Size1/3`,
  `TabsVariant::Underline/Outline`, etc.) are crate extensions and are outside
  the 1:1 default comparison.

## Regenerating

```bash
# Rust side (writes a 900x810 PNG)
cargo run -p egui-shadcn --example parity -- --screenshot crates/egui-shadcn/docs/parity/assets/egui-after.png

# Keep the parity values locked
cargo test -p egui-shadcn --test parity
```

For the reference, serve the repository root and capture
`crates/egui-shadcn/docs/parity/reference.html` at 900 × 810 with Playwright:

```js
await page.goto("http://127.0.0.1:8766/crates/egui-shadcn/docs/parity/reference.html");
await page.waitForTimeout(2500); // let the Tailwind browser build finish
await page.screenshot({
  path: "crates/egui-shadcn/docs/parity/assets/reference.png",
  fullPage: true,
  scale: "css",
});
```

`reference.html` loads Tailwind v4 from the CDN, so regeneration needs network
access once. The font faces are read from
`crates/shadcn-common/assets/fonts`.
