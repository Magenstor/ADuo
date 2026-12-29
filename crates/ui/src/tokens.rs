//! Every color and text size of the app. `just check` refuses them anywhere else.

use std::sync::Arc;

use gpui_kit::{FontFeatures, FontWeight, Styled, rems};

/// Colors with a name in `DESIGN.md`.
pub mod color {
    use gpui_kit::Rgba;

    pub const WINDOW: Rgba = solid(0x00, 0x00, 0x00);
    pub const CARD: Rgba = solid(0x1e, 0x1e, 0x1e);
    pub const INK: Rgba = solid(0xff, 0xff, 0xff);
    pub const MUTED: Rgba = solid(0xa3, 0xa3, 0xa3);
    pub const RULE: Rgba = solid(0x3a, 0x3a, 0x3a);
    pub const BUTTON_BORDER: Rgba = solid(0x44, 0x44, 0x44);
    pub const ACCENT: Rgba = solid(0x00, 0x59, 0xd1);
    pub const ACCENT_HOVER: Rgba = solid(0x0a, 0x66, 0xe0);
    pub const ACCENT_PRESSED: Rgba = solid(0x00, 0x4c, 0xb3);
    pub const FOCUS: Rgba = solid(0x00, 0x91, 0xff);
    /// One color per pot, in this order.
    pub const POTS: [Rgba; 4] = [
        solid(0x22, 0xb1, 0x4c),
        solid(0x0a, 0x84, 0xff),
        solid(0xe0, 0x76, 0x1a),
        solid(0xc9, 0x3a, 0xe0),
    ];
    pub const WARNING: Rgba = solid(0xe3, 0xb0, 0x12);
    pub const INCOME: Rgba = solid(0xc7, 0xc7, 0xcc);
    pub const DANGER: Rgba = solid(0xff, 0x6b, 0x6d);

    pub const CLEAR: Rgba = translucent(WINDOW, 0.);
    pub const GLASS: Rgba = translucent(solid(38, 38, 40), 0.86);
    pub const GLASS_BORDER: Rgba = translucent(INK, 0.17);
    /// Darkens the screen behind a dialog.
    pub const SCRIM: Rgba = translucent(WINDOW, 0.5);
    /// Menus open over other controls, so nothing shows through them.
    pub const MENU: Rgba = solid(38, 38, 40);

    /// Fields and quiet buttons lighten whatever is behind them.
    pub const FILL: Rgba = translucent(INK, 0.09);
    pub const FILL_HOVER: Rgba = translucent(INK, 0.12);
    pub const FILL_PRESSED: Rgba = translucent(INK, 0.05);
    /// Solid, because glass lets white content through and the text of a field would lose contrast.
    pub const FILL_ON_GLASS: Rgba = solid(0x32, 0x32, 0x32);
    pub const FILL_ON_GLASS_HOVER: Rgba = solid(0x39, 0x39, 0x39);
    pub const FILL_ON_GLASS_PRESSED: Rgba = solid(0x2a, 0x2a, 0x2a);

    const fn solid(red: u8, green: u8, blue: u8) -> Rgba {
        Rgba {
            r: red as f32 / 255.,
            g: green as f32 / 255.,
            b: blue as f32 / 255.,
            a: 1.,
        }
    }

    const fn translucent(color: Rgba, a: f32) -> Rgba {
        Rgba { a, ..color }
    }
}

/// Corner radii. Buttons and switches are fully round.
pub mod radius {
    use gpui_kit::{Pixels, px};

    pub const SIDEBAR: Pixels = px(30.);
    pub const CARD: Pixels = px(26.);
    pub const DIALOG: Pixels = px(34.);
    pub const CONTROL: Pixels = px(16.);
    /// A row sits 8 px inside its card, so its corners follow the card's.
    pub const ROW: Pixels = px(18.);
    pub const BAR: Pixels = px(3.);
    pub const ROUND: Pixels = px(9999.);
}

/// The text sizes of `DESIGN.md`.
pub trait TextStyles: Styled {
    /// The one number a screen is about.
    fn text_figure(self) -> Self {
        self.text_size(rems(5.25)).font_weight(FontWeight::BOLD)
    }

    fn text_title(self) -> Self {
        self.text_size(rems(1.75)).font_weight(FontWeight::BOLD)
    }

    fn text_section(self) -> Self {
        self.text_size(rems(1.0625))
            .font_weight(FontWeight::SEMIBOLD)
    }

    fn text_body(self) -> Self {
        self.text_size(rems(0.9375))
    }

    /// The size gpui-kit gives to buttons and fields.
    fn text_control(self) -> Self {
        self.text_size(rems(0.875))
    }

    fn text_note(self) -> Self {
        self.text_size(rems(0.8125))
    }

    /// Digits of equal width, so amounts line up in a column.
    fn tabular(self) -> Self {
        self.font_features(FontFeatures(Arc::new(vec![("tnum".into(), 1)])))
    }
}

impl<E: Styled> TextStyles for E {}
