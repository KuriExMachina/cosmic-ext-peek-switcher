#[path = "../config.rs"]
mod config;

use config::{APP_ID, CONFIG_VERSION, PeekSwitcherConfig};
use cosmic::app::{Core, Task};
use cosmic::iced::platform_specific::shell::commands::blur;
use cosmic::iced::platform_specific::shell::commands::popup::destroy_popup;
use cosmic::iced::runtime::platform_specific::wayland::CornerRadius;
use cosmic::iced::window::Id;
use cosmic::iced::{Limits, Point, Rectangle, Size, Subscription};
use cosmic::surface::action::LiveSettings;
use cosmic::widget::{self, column, row, text, toggler};
use cosmic::{Application, Element};
use cosmic_config::CosmicConfigEntry;

pub fn main() -> cosmic::iced::Result {
    cosmic::applet::run::<PeekSwitcherApplet>(())
}

#[derive(Clone, Debug)]
enum Msg {
    TogglePopup,
    PopupClosed(Id),
    ConfigUpdated(PeekSwitcherConfig),
    SetConfig(PeekSwitcherConfig),
}

struct PeekSwitcherApplet {
    core: Core,
    popup: Option<Id>,
    config: PeekSwitcherConfig,
    config_ctx: Option<cosmic_config::Config>,
}

impl Application for PeekSwitcherApplet {
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    type Message = Msg;

    const APP_ID: &'static str = "dev.cosmicext.PeekSwitcherApplet";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Self::Message>) {
        let (config_ctx, config) = PeekSwitcherConfig::load();
        (
            Self {
                core,
                popup: None,
                config,
                config_ctx,
            },
            Task::none(),
        )
    }

    fn on_close_requested(&self, id: Id) -> Option<Self::Message> {
        Some(Msg::PopupClosed(id))
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        cosmic_config::config_subscription::<_, PeekSwitcherConfig>(
            "peek-applet-config",
            APP_ID.into(),
            CONFIG_VERSION,
        )
        .map(|update| Msg::ConfigUpdated(update.config))
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        match message {
            Msg::TogglePopup => {
                return if let Some(p) = self.popup.take() {
                    destroy_popup(p)
                } else {
                    let new_id = Id::unique();
                    self.popup.replace(new_id);
                    let mut popup_settings = self.core.applet.get_popup_settings(
                        self.core.main_window_id().unwrap(),
                        new_id,
                        None,
                        None,
                        None,
                    );
                    popup_settings.positioner.size_limits = Limits::NONE
                        .max_width(372.0)
                        .min_width(300.0)
                        .min_height(100.0)
                        .max_height(600.0);

                    let active_theme = cosmic::theme::active();
                    let cosmic_theme = active_theme.cosmic();
                    let frosted = cosmic_theme.frosted_applets;
                    let r = cosmic_theme.corner_radii.radius_m;
                    let corners = CornerRadius {
                        top_left: r[0] as u32,
                        top_right: r[1] as u32,
                        bottom_left: r[3] as u32,
                        bottom_right: r[2] as u32,
                    };

                    let popup_task = cosmic::surface::surface_task::<Msg>(
                        cosmic::surface::action::simple_popup::<Msg>(
                            move || LiveSettings {
                                padding: None,
                                corners: Some(corners),
                                blur: Some(frosted),
                            },
                            move || popup_settings.clone(),
                            None::<fn() -> cosmic::Element<'static, cosmic::Action<Msg>>>,
                        ),
                    );
                    let blur_rect = if frosted {
                        Some(vec![Rectangle::new(Point::ORIGIN, Size::INFINITE)])
                    } else {
                        None
                    };
                    popup_task.chain(blur::blur(new_id, blur_rect).discard())
                };
            }
            Msg::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
                }
            }
            Msg::ConfigUpdated(cfg) => {
                self.config = cfg;
            }
            Msg::SetConfig(cfg) => {
                if let Some(ctx) = &self.config_ctx {
                    let _ = cfg.write_entry(ctx);
                }
                self.config = cfg;
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Self::Message> {
        self.core
            .applet
            .icon_button("window-swap-symbolic")
            .on_press(Msg::TogglePopup)
            .into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Self::Message> {
        let cfg = &self.config;
        let toggle_row = |label: &'static str, value: bool, update: fn(&mut PeekSwitcherConfig, bool)| {
            let next = cfg.clone();
            cosmic::applet::padded_control(
                row![
                    text::body(label),
                    widget::Space::new().width(cosmic::iced::Length::Fill),
                    toggler(value).on_toggle(move |v| {
                        let mut updated = next.clone();
                        update(&mut updated, v);
                        Msg::SetConfig(updated)
                    }),
                ]
                .align_y(cosmic::iced::Alignment::Center),
            )
        };

        let content = column![
            cosmic::applet::padded_control(text::title4("Peek Switcher")),
            widget::divider::horizontal::default(),
            toggle_row("Icon-only mode (macOS style)", cfg.icon_only_mode, |c, v| {
                c.icon_only_mode = v
            }),
            toggle_row(
                "Show title above each window",
                cfg.show_tile_label,
                |c, v| c.show_tile_label = v
            ),
            toggle_row(
                "Show selected window title",
                cfg.show_selected_title,
                |c, v| c.show_selected_title = v
            ),
            toggle_row(
                "Show close button on hover",
                cfg.show_close_on_hover,
                |c, v| c.show_close_on_hover = v
            ),
            toggle_row(
                "Current monitor windows only",
                cfg.current_workspace_only,
                |c, v| c.current_workspace_only = v
            ),
        ]
        .padding([8, 0]);

        self.core.applet.popup_container(content).into()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}
