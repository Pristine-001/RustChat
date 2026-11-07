
use eframe::egui;
use chrono::Local;
use std::collections::BTreeMap;

fn main() -> eframe::Result {
    env_logger::init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
        .with_inner_size([700.0, 650.0]),
        ..Default::default()
    };

    eframe::run_native(
        "RustCord (Closed BETA)",
                       options,
                       Box::new(|cc| Ok(Box::new(RustCord::new(cc)))),
    )
}

#[derive(serde::Deserialize, serde::Serialize, Clone)]
struct Message {
    username: String,
    content: String,
    timestamp: String,
}

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
struct RustCord {
    username: String,
    message_input: String,
    channels: BTreeMap<String, Vec<Message>>,
    current_channel: String,
}

impl Default for RustCord {
    fn default() -> Self {
        let mut channels = BTreeMap::new();

        channels.insert("general".to_string(), Vec::new());
        channels.insert("coding".to_string(), Vec::new());

        Self {
            username: "coolguy".to_string(),
            message_input: String::new(),
            channels,
            current_channel: "general".to_string(),
        }
    }
}

impl RustCord {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(storage) = cc.storage {
            if let Some(saved) = storage.get_string("rustcord_data") {
                if let Ok(mut app) = serde_json::from_str::<Self>(&saved) {
                    app.channels.entry("general".to_string()).or_default();
                    app.channels.entry("coding".to_string()).or_default();
                    return app;
                }
            }
        }

        Self::default()
    }

    fn send_message(&mut self) {
        let content = self.message_input.trim().to_string();

        if content.is_empty() {
            return;
        }

        let message = Message {
            username: self.username.clone(),
            content,
            timestamp: Local::now().format("%H:%M").to_string(),
        };

        self.channels
        .entry(self.current_channel.clone())
        .or_default()
        .push(message);

        self.message_input.clear();
    }
}

impl eframe::App for RustCord {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if let Ok(data) = serde_json::to_string(self) {
            storage.set_string("rustcord_data", data);
        }
    }

    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        _frame: &mut eframe::Frame,
    ) {
        let mut send_requested = false;
        let mut delete_requested: Option<usize> = None;

        egui::Panel::top("header").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("RustCord");
                ui.separator();
                ui.label("Closed BETA");

                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                               |ui| {
                                   ui.label("● Connected");
                               },
                );
            });
        });

        // MESSAGE INPUT
        egui::Panel::bottom("message_input_panel").show(ui, |ui| {
            ui.separator();

            ui.horizontal(|ui| {
                let hint = format!(
                    "Message #{}...",
                    self.current_channel
                );

                let width = (ui.available_width() - 60.0).max(80.0);

                let response = ui.add_sized(
                    [width, 30.0],
                    egui::TextEdit::singleline(
                        &mut self.message_input
                    )
                    .hint_text(hint)
                );

                if response.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                    {
                        send_requested = true;
                    }

                    if ui.button("Send").clicked() {
                        send_requested = true;
                    }
            });
        });

        // SIDEBAR
        egui::Panel::left("sidebar")
        .default_size(150.0)
        .show(ui, |ui| {
            ui.heading("Channels");
            ui.separator();

            if ui.selectable_label(
                self.current_channel == "general",
                "# general",
            ).clicked() {
                self.current_channel = "general".to_string();
            }

            if ui.selectable_label(
                self.current_channel == "coding",
                "# coding",
            ).clicked() {
                self.current_channel = "coding".to_string();
            }

            ui.add_space(20.0);

            ui.heading("Account");
            ui.separator();
            ui.label(&self.username);
        });

        // CHAT
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading(format!("# {}", self.current_channel));
            ui.separator();

            egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .show(ui, |ui| {

                if let Some(messages) =
                    self.channels.get(&self.current_channel)
                    {
                        for (index, message) in messages.iter().enumerate() {
                            let copy_text = message.content.clone();
                            let row_width = ui.available_width();

                            let row = egui::Frame::group(ui.style())
                            .show(ui, |message_ui| {
                                message_ui.set_min_width(row_width);

                                message_ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.strong(&message.username);

                                        ui.small(
                                            egui::RichText::new(
                                                &message.timestamp
                                            ).weak()
                                        );
                                    });

                                    ui.label(&message.content);
                                });
                            });

                            row.response.container_context_menu(|menu| {
                                if menu.button("Copy Message").clicked() {
                                    menu.ctx().copy_text(
                                        copy_text.clone()
                                    );
                                    menu.close();
                                }

                                if menu.button("Delete Message").clicked() {
                                    delete_requested = Some(index);
                                    menu.close();
                                }
                            });

                            ui.add_space(5.0);
                        }
                    }
            });
        });

        if let Some(index) = delete_requested {
            if let Some(messages) =
                self.channels.get_mut(&self.current_channel)
                {
                    if index < messages.len() {
                        messages.remove(index);
                    }
                }
        }

        if send_requested {
            self.send_message();
        }
    }
}
