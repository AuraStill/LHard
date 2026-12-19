//! Shared controls, text metrics, and terminal palettes.
use super::*;
pub(super) const BG: u32 = 0x0a0e10;
pub(super) const SIDE: u32 = 0x0f1416;
pub(super) const PANEL: u32 = 0x11181b;
pub(super) const EDGE: u32 = 0x263034;
pub(super) const HI: u32 = 0x1b272a;
pub(super) const INK: u32 = 0xedf5f3;
pub(super) const SUB: u32 = 0xb2c1c3;
pub(super) const DIM: u32 = 0x86989f;
pub(super) const GOLD: u32 = 0xffc574;
pub(super) const WARN: u32 = 0xff9986;
pub(super) const THEME: [(S, u32, u32, u32); 4] = [
    ("磷光绿", 0x65f6a3, 0x143226, 0x0e201b),
    ("冰川蓝", 0x69d9ff, 0x143042, 0x0e202a),
    ("琥珀色", 0xffc765, 0x392b18, 0x251e13),
    ("紫罗兰", 0xc2a2ff, 0x302442, 0x21192e),
];
pub(super) fn row() -> Div {
    div().flex().flex_row().items_center()
}
pub(super) fn col() -> Div {
    div().flex().flex_col()
}
pub(super) fn spacer() -> Div {
    div().flex_1()
}
pub(super) fn rule() -> Div {
    div().h(px(1.)).flex_none().w_full().bg(rgb(EDGE))
}
pub(super) fn label(s: impl Into<SharedString>, size: f32, color: u32) -> Div {
    div()
        .text_size(px(size))
        .line_height(px((size * 1.46).ceil()))
        .text_color(rgb(color))
        .child(s.into())
}
pub(super) fn bold(s: impl Into<SharedString>, size: f32, c: u32) -> Div {
    label(s, size, c).font_weight(FontWeight::SEMIBOLD)
}
pub(super) fn mono(s: impl Into<SharedString>, size: f32, color: u32) -> Div {
    label(s, size, color).font_family("Menlo")
}
pub(super) fn ic(name: S, s: f32, c: u32) -> Svg {
    svg().path(name).size(px(s)).flex_none().text_color(rgb(c))
}
pub(super) fn panel() -> Div {
    col()
        .flex_none()
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(EDGE))
        .rounded(px(10.))
}
pub(super) fn pad() -> Div {
    panel().p(px(20.)).gap(px(12.))
}
pub(super) fn tap(id: impl Into<ElementId>, view: Div, a: Act, cx: &Cx) -> Stateful<Div> {
    view.id(id)
        .cursor_pointer()
        .active(|s| s.opacity(0.70))
        .on_click(cx.listener(move |app, _, _, cx| app.dispatch(a, cx)))
}
pub(super) fn btn(
    id: impl Into<ElementId>,
    s: impl Into<SharedString>,
    icon: S,
    a: Act,
    cx: &Cx,
) -> Stateful<Div> {
    tap(
        id,
        row()
            .flex_none()
            .justify_center()
            .h(px(35.))
            .px(px(13.))
            .gap(px(7.))
            .bg(rgb(HI))
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(EDGE))
            .when(!icon.is_empty(), |v| v.child(ic(icon, 15., SUB)))
            .child(label(s, 13., INK)),
        a,
        cx,
    )
    .hover(|s| s.bg(rgb(0x2c393c)))
}
pub(super) fn badge(s: impl Into<SharedString>, c: u32) -> Div {
    row()
        .flex_none()
        .px(px(8.))
        .h(px(23.))
        .rounded(px(4.))
        .bg(rgba(c << 8 | 24))
        .child(label(s, 12., c))
}
pub(super) fn sprite(n: usize) -> Div {
    row()
        .size(px(40.))
        .justify_center()
        .rounded(px(7.))
        .bg(rgb(0x1a2428))
        .child(img(ImageSource::Resource(Resource::Embedded(SPRITES[n].into()))).size(px(32.)))
}
pub(super) fn line_item(id: impl Into<ElementId>, content: Div, a: Act, cx: &Cx) -> Stateful<Div> {
    tap(
        id,
        content
            .flex_none()
            .gap(px(13.))
            .px(px(16.))
            .child(ic("chev", 16., DIM)),
        a,
        cx,
    )
    .hover(|s| s.bg(rgb(HI)))
}
impl Studio {
    pub(super) fn green(&self) -> u32 {
        THEME[self.progress.theme].1
    }
    pub(super) fn tint(&self) -> u32 {
        THEME[self.progress.theme].2
    }
    pub(super) fn dim(&self) -> u32 {
        THEME[self.progress.theme].3
    }
    pub(super) fn para(&self, s: impl Into<SharedString>) -> Div {
        let f = [15., 17., 19.][self.progress.text];
        label(s, f, 0xcdd9d9).line_height(px(f * 1.83))
    }
    pub(super) fn primary(
        &self,
        id: impl Into<ElementId>,
        s: impl Into<SharedString>,
        icon: S,
        a: Act,
        cx: &Cx,
    ) -> Stateful<Div> {
        tap(
            id,
            row()
                .flex_none()
                .justify_center()
                .h(px(38.))
                .px(px(18.))
                .gap(px(8.))
                .bg(rgb(self.green()))
                .rounded(px(6.))
                .when(!icon.is_empty(), |v| v.child(ic(icon, 16., BG)))
                .child(bold(s, 14., BG)),
            a,
            cx,
        )
        .hover(|v| v.opacity(0.86))
    }
    pub(super) fn heading(&self, icon: S, s: S, more: S, a: Act, cx: &Cx) -> Div {
        row()
            .w_full()
            .gap(px(9.))
            .h(px(24.))
            .child(ic(icon, 19., self.green()))
            .child(bold(s, 17., INK))
            .child(spacer())
            .child(
                tap(
                    more,
                    row()
                        .gap(px(4.))
                        .child(label(more, 13., DIM))
                        .child(ic("arrow", 15., DIM)),
                    a,
                    cx,
                )
                .hover(|v| v.opacity(0.65)),
            )
    }
}
