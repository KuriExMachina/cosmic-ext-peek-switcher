use cosmic::cctk::wayland_client::Proxy;
use cosmic::iced::core::text::{Ellipsize, EllipsizeHeightLimit};
use cosmic::iced::platform_specific::shell::subsurface_widget::Subsurface;
use cosmic::iced::widget::{column, row};
use cosmic::iced::{Alignment, Border, Color, Length, Shadow};
use cosmic::widget;

use crate::backend::{self, CaptureImage};
use crate::config::PeekSwitcherConfig;
use crate::{App, Msg, Toplevel};

const GAP: f32 = 12.0;
const PANEL_PAD: f32 = 16.0;
const TILE_SPACING: f32 = 4.0;
const HEADER_HEIGHT: f32 = 22.0;
const FOOTER_HEIGHT: f32 = 24.0;
const PANEL_INNER_SPACING: f32 = 10.0;

#[derive(Clone, Copy, Debug)]
pub(crate) struct GridGeometry {
    pub tile_w: f32,
    pub preview_w: f32,
    pub preview_h: f32,
    pub cols: usize,
    pub panel_w: f32,
    pub panel_h: f32,
}

pub(crate) fn compute_geometry(
    count: usize,
    out_w: f32,
    out_h: f32,
    cfg: &PeekSwitcherConfig,
) -> GridGeometry {
    if count == 0 {
        return GridGeometry {
            tile_w: 240.0,
            preview_w: 228.0,
            preview_h: 128.0,
            cols: 1,
            panel_w: 280.0,
            panel_h: 80.0,
        };
    }

    let max_panel_w = (out_w * 0.88).max(320.0);
    let max_panel_h = (out_h * 0.82).max(240.0);
    let header_total = if cfg.show_tile_label {
        HEADER_HEIGHT + TILE_SPACING
    } else {
        0.0
    };
    let footer_total = if cfg.show_selected_title {
        FOOTER_HEIGHT + PANEL_INNER_SPACING
    } else {
        0.0
    };

    let (mut tile_w, mut preview_w, mut preview_h, mut cols) = if cfg.icon_only_mode {
        let tw: f32 = 132.0;
        let ib: f32 = 96.0;
        let c = (((max_panel_w - PANEL_PAD * 2.0 + GAP) / (tw + GAP)).floor() as usize).clamp(1, 9);
        (tw, ib, ib, c)
    } else {
        let tw: f32 = if count <= 5 { 280.0 } else { 244.0 };
        let pw = tw - 12.0;
        let ph = pw * 9.0 / 16.0;
        let c = (((max_panel_w - PANEL_PAD * 2.0 + GAP) / (tw + GAP)).floor() as usize).clamp(1, 6);
        (tw, pw, ph, c)
    };

    let mut rows_count = count.div_ceil(cols);
    let tile_h = preview_h + header_total + 8.0; // 8px vertical button padding
    let mut needed_h = PANEL_PAD * 2.0
        + footer_total
        + rows_count as f32 * tile_h
        + (rows_count.saturating_sub(1)) as f32 * GAP;

    if needed_h > max_panel_h {
        let avail_for_tiles = (max_panel_h - PANEL_PAD * 2.0 - footer_total).max(100.0);
        let max_row_h =
            (avail_for_tiles - (rows_count.saturating_sub(1)) as f32 * GAP) / rows_count as f32;
        if cfg.icon_only_mode {
            preview_h = (max_row_h - header_total - 8.0).max(56.0);
            preview_w = preview_h;
            tile_w = (preview_w + 28.0).max(88.0);
            cols = (((max_panel_w - PANEL_PAD * 2.0 + GAP) / (tile_w + GAP)).floor() as usize)
                .clamp(1, 12);
        } else {
            preview_h = (max_row_h - header_total - 8.0).max(72.0);
            preview_w = preview_h * 16.0 / 9.0;
            tile_w = (preview_w + 12.0).max(140.0);
            cols = (((max_panel_w - PANEL_PAD * 2.0 + GAP) / (tile_w + GAP)).floor() as usize)
                .clamp(1, 8);
        }
        rows_count = count.div_ceil(cols);
        let adjusted_tile_h = preview_h + header_total + 8.0;
        needed_h = PANEL_PAD * 2.0
            + footer_total
            + rows_count as f32 * adjusted_tile_h
            + (rows_count.saturating_sub(1)) as f32 * GAP;
    }

    let used_cols = count.min(cols);
    let panel_w =
        (PANEL_PAD * 2.0 + used_cols as f32 * tile_w + (used_cols.saturating_sub(1)) as f32 * GAP)
            .ceil();
    let panel_h = needed_h.ceil();

    GridGeometry {
        tile_w,
        preview_w,
        preview_h,
        cols,
        panel_w,
        panel_h,
    }
}

fn capture_image(image: Option<&CaptureImage>, alpha: f32) -> cosmic::Element<'static, Msg> {
    if let Some(image) = image {
        #[cfg(feature = "no-subsurfaces")]
        {
            let _ = alpha;
            widget::Image::new(image.image.clone()).into()
        }
        #[cfg(not(feature = "no-subsurfaces"))]
        {
            Subsurface::new(image.wl_buffer.clone())
                .alpha(alpha)
                .transform(image.transform)
                .into()
        }
    } else {
        widget::Space::new().into()
    }
}

fn tile_close_button(handle: backend::ExtForeignToplevelHandleV1) -> cosmic::Element<'static, Msg> {
    widget::button::custom(
        widget::icon::from_name("window-close-symbolic")
            .symbolic(true)
            .size(14),
    )
    .class(cosmic::theme::Button::Destructive)
    .padding([2, 4])
    .on_press(Msg::CloseToplevel(handle))
    .into()
}

/// Centered switcher panel sized directly to the grid contents, styled with
/// COSMIC's native popup theme tokens and compositor blur.
pub(crate) fn switcher_surface<'a>(
    app: &'a App,
    geom: GridGeometry,
) -> cosmic::Element<'a, Msg> {
    let cfg = &app.switcher_config;

    let tiles: Vec<cosmic::Element<'a, Msg>> = app
        .switcher_order
        .iter()
        .enumerate()
        .filter_map(|(i, handle)| {
            let toplevel = app.toplevels.iter().find(|t| &t.handle == handle)?;
            let is_hovered = app.hovered_toplevel.as_ref() == Some(&toplevel.handle.id());
            Some(switcher_tile(
                toplevel,
                i == app.switcher_selected,
                is_hovered,
                cfg,
                geom,
            ))
        })
        .collect();

    let mut rows_vec: Vec<cosmic::Element<'a, Msg>> =
        Vec::with_capacity(tiles.len().div_ceil(geom.cols));
    let mut iter = tiles.into_iter();
    loop {
        let chunk: Vec<cosmic::Element<'a, Msg>> = iter.by_ref().take(geom.cols).collect();
        if chunk.is_empty() {
            break;
        }
        rows_vec.push(row(chunk).spacing(GAP).align_y(Alignment::Center).into());
    }

    let mut panel_children: Vec<cosmic::Element<'a, Msg>> =
        vec![column(rows_vec).spacing(GAP).align_x(Alignment::Center).into()];

    if cfg.show_selected_title {
        let selected_title = app
            .switcher_order
            .get(app.switcher_selected)
            .and_then(|h| app.toplevels.iter().find(|t| &t.handle == h))
            .map(|t| {
                if t.info.title.is_empty() {
                    t.info.app_id.clone()
                } else {
                    t.info.title.clone()
                }
            })
            .unwrap_or_default();

        panel_children.push(
            widget::container(
                widget::text::body(selected_title)
                    .ellipsize(Ellipsize::End(EllipsizeHeightLimit::Lines(1))),
            )
            .height(Length::Fixed(FOOTER_HEIGHT))
            .center_x(Length::Fill)
            .center_y(Length::Fixed(FOOTER_HEIGHT))
            .into(),
        );
    }

    let panel_contents = column(panel_children)
        .spacing(PANEL_INNER_SPACING)
        .align_x(Alignment::Center);

    widget::container(panel_contents)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(PANEL_PAD)
        .class(cosmic::theme::Container::custom(|theme| {
            let cosmic = theme.cosmic();
            let bg = cosmic.background(theme.transparent);
            cosmic::iced::widget::container::Style {
                text_color: Some(bg.on.into()),
                icon_color: Some(bg.on.into()),
                background: Some(Color::from(bg.base).into()),
                border: Border {
                    color: bg.divider.into(),
                    width: 1.0,
                    radius: cosmic.corner_radii.radius_m.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        }))
        .into()
}

fn switcher_tile<'a>(
    toplevel: &'a Toplevel,
    selected: bool,
    is_hovered: bool,
    cfg: &PeekSwitcherConfig,
    geom: GridGeometry,
) -> cosmic::Element<'a, Msg> {
    let show_dynamic_header = !cfg.show_tile_label && cfg.show_close_on_hover && is_hovered;
    let show_header = cfg.show_tile_label || show_dynamic_header;

    // When labels are hidden globally, keep thumbnails centered with zero
    // reserved header gap; on hover, dynamically reveal [title, x] inside the
    // tile's existing height so neighbors never shift.
    let actual_preview_h = if show_dynamic_header {
        (geom.preview_h - (HEADER_HEIGHT + TILE_SPACING)).max(40.0)
    } else {
        geom.preview_h
    };
    let actual_preview_w = if show_dynamic_header && !cfg.icon_only_mode {
        (actual_preview_h * 16.0 / 9.0).min(geom.preview_w)
    } else {
        geom.preview_w
    };

    let icon_size = if cfg.icon_only_mode {
        (actual_preview_w * 0.62) as u16
    } else {
        48
    };

    let preview_inner: cosmic::Element<'a, Msg> = if !cfg.icon_only_mode && toplevel.img.is_some()
    {
        capture_image(toplevel.img.as_ref(), 1.0)
    } else {
        let placeholder_icon: cosmic::Element<'a, Msg> = if let Some(path) = &toplevel.icon {
            widget::icon(widget::icon::from_path(path.clone()))
                .size(icon_size)
                .into()
        } else {
            widget::icon::from_name("application-x-executable-symbolic")
                .size(icon_size)
                .into()
        };
        widget::container(placeholder_icon)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .class(cosmic::theme::Container::custom(|theme| {
                let cosmic = theme.cosmic();
                cosmic::iced::widget::container::Style {
                    background: Some(
                        Color::from(cosmic.background(false).component.base).into(),
                    ),
                    border: Border {
                        radius: cosmic.corner_radii.radius_s.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }
            }))
            .into()
    };

    let image = widget::container(preview_inner)
        .width(Length::Fixed(actual_preview_w))
        .height(Length::Fixed(actual_preview_h))
        .center_x(Length::Fixed(actual_preview_w))
        .center_y(Length::Fixed(actual_preview_h));

    let preview = widget::button::custom(image)
        .selected(selected)
        .class(cosmic::theme::Button::Image)
        .on_press(Msg::ActivateToplevel(toplevel.handle.clone()));

    let mut tile_parts: Vec<cosmic::Element<'a, Msg>> = Vec::with_capacity(2);

    if show_header {
        let mut header_items: Vec<cosmic::Element<'a, Msg>> = Vec::with_capacity(3);
        if let Some(path) = &toplevel.icon {
            header_items.push(
                widget::icon(widget::icon::from_path(path.clone()))
                    .size(16)
                    .into(),
            );
        }
        let label_text = if toplevel.info.title.is_empty() {
            toplevel.info.app_id.clone()
        } else {
            toplevel.info.title.clone()
        };
        header_items.push(
            widget::container(
                widget::text::caption(label_text)
                    .ellipsize(Ellipsize::End(EllipsizeHeightLimit::Lines(1))),
            )
            .width(Length::Fill)
            .into(),
        );

        if cfg.show_close_on_hover {
            header_items.push(
                crate::widgets::visibility_wrapper(
                    tile_close_button(toplevel.handle.clone()),
                    is_hovered,
                )
                .into(),
            );
        }

        let header = row(header_items)
            .spacing(6)
            .padding([0, 4])
            .align_y(Alignment::Center)
            .height(Length::Fixed(HEADER_HEIGHT))
            .width(Length::Fixed(geom.tile_w));
        tile_parts.push(header.into());
    }

    tile_parts.push(preview.into());

    let id = toplevel.handle.id();
    let tile_content = column(tile_parts)
        .spacing(TILE_SPACING)
        .align_x(Alignment::Center);

    let tile_box = if show_dynamic_header {
        widget::container(tile_content)
            .width(Length::Fixed(geom.tile_w))
            .center_x(Length::Fixed(geom.tile_w))
    } else {
        widget::container(tile_content).width(Length::Fixed(geom.tile_w))
    };

    widget::mouse_area(tile_box)
        .on_enter(Msg::HoverToplevelEnter(id.clone()))
        .on_exit(Msg::HoverToplevelExit(id))
        .on_middle_press(Msg::CloseToplevel(toplevel.handle.clone()))
        .into()
}
