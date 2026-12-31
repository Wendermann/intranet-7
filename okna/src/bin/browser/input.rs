use super::*;

impl App {
    pub(super) fn pointer_lock(&mut self, ctx: &Context, tab: Option<u64>) {
        if self.locked == tab {
            return;
        }
        self.locked = tab;
        // X11 oferuje Confined z surowym ruchem myszy, Wayland oferuje Locked.
        let mode = if tab.is_none() {
            CursorGrab::None
        } else if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            CursorGrab::Locked
        } else {
            CursorGrab::Confined
        };
        ctx.send_viewport_cmd(ViewportCommand::CursorGrab(mode));
        ctx.send_viewport_cmd(ViewportCommand::CursorVisible(tab.is_none()));
    }

    pub(super) fn page_input(&mut self, ctx: &Context, hidden: bool) {
        let focused = !hidden && ctx.input(|i| i.focused);
        let escape = ctx.input(|i| i.key_pressed(Key::Escape));
        let blocked = self.tabs.get(&self.active).is_some_and(|t| !t.questions.is_empty());
        if (self.focused && !focused) || (self.locked.is_some() && (escape || blocked || !focused || self.focus)) {
            self.pointer_lock(ctx, None);
            if self.active != 0 {
                self.client.send(json!({"t":"event","tab":self.active,"type":"blur"}));
            }
        }
        self.focused = focused;
        if let Some(tab) = self.locked {
            ctx.set_cursor_icon(CursorIcon::None);
            let motion = ctx.input(|i| i.pointer.motion().unwrap_or_else(|| i.pointer.delta()));
            if motion != Vec2::ZERO {
                self.client.send(json!({"t":"event","tab":tab,"type":"mousemove",
                    "detail":{"dx":motion.x,"dy":motion.y}}));
            }
            for event in ctx.input(|i| i.events.clone()) {
                if let Event::Key {
                    key,
                    pressed,
                    repeat: false,
                    ..
                } = event
                {
                    let kind = if pressed { "keydown" } else { "keyup" };
                    self.client
                        .send(json!({"t":"event","tab":tab,"type":kind,"detail":{"key":key.name()}}));
                }
            }
        }
    }
}
