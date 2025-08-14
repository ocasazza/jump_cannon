use std::sync::{Arc, Mutex};
use crate::state::{UiState, SharedAppState};

pub fn build_ui_with_cached_data(
    ctx: &egui::Context,
    ui_state: &mut UiState,
) -> (Option<String>, bool) {
    // Simple test window like the working example
    egui::Window::new("Test Window")
        .default_open(true)
        .show(ctx, |ui| {
            if ui.add(egui::Button::new("Click me")).clicked() {
                log::info!("BUTTON PRESSED - UI IS WORKING!");
            }
            ui.label("This is a test label");
        });

    (None, false)
}

pub fn build_ui(
    ctx: &egui::Context,
    ui_state: &mut UiState,
    shared_state: &Arc<Mutex<SharedAppState>>,
) -> (Option<String>, bool) {
    // Debug log to confirm new UI is being called
    log::info!("NEW UI MODULE: build_ui called!");

    // Ensure proper text rendering settings
    ctx.set_debug_on_hover(true);

    // Use egui's built-in dark theme - this should work with default fonts
    ctx.set_visuals(egui::Visuals::dark());

    // Add a simple test window with colored rectangles to verify rendering
    egui::Window::new("RENDERING TEST")
        .default_open(true)
        .fixed_size(egui::Vec2::new(300.0, 200.0))
        .show(ctx, |ui| {
            // Draw colored rectangles to test if egui is rendering at all
            ui.painter().rect_filled(
                egui::Rect::from_min_size(ui.cursor().min, egui::Vec2::new(100.0, 20.0)),
                0.0,
                egui::Color32::RED,
            );
            ui.add_space(25.0);

            ui.painter().rect_filled(
                egui::Rect::from_min_size(ui.cursor().min, egui::Vec2::new(100.0, 20.0)),
                0.0,
                egui::Color32::GREEN,
            );
            ui.add_space(25.0);

            ui.painter().rect_filled(
                egui::Rect::from_min_size(ui.cursor().min, egui::Vec2::new(100.0, 20.0)),
                0.0,
                egui::Color32::BLUE,
            );
            ui.add_space(25.0);

            // Try a simple button with background color
            if ui.add(egui::Button::new("CLICK ME").fill(egui::Color32::YELLOW)).clicked() {
                log::info!("BUTTON CLICKED - UI IS WORKING!");
            }

            // Try different text rendering approaches
            ui.colored_label(egui::Color32::WHITE, "WHITE TEXT");
            ui.colored_label(egui::Color32::YELLOW, "YELLOW TEXT");

            // Try text with background
            ui.label(egui::RichText::new("TEXT WITH BACKGROUND").background_color(egui::Color32::RED).color(egui::Color32::WHITE));

            // Try different font sizes
            ui.label(egui::RichText::new("LARGE TEXT").size(24.0).color(egui::Color32::GREEN));
            ui.label(egui::RichText::new("SMALL TEXT").size(12.0).color(egui::Color32::BLUE));

            // Try monospace font
            ui.label(egui::RichText::new("MONOSPACE TEXT").family(egui::FontFamily::Monospace).color(egui::Color32::CYAN));
        });

    let mut sample_to_load = None;
    let mut reset_layout = false;

    // Top panel with controls
    egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.label("Jump Cannon - GPU Graph Renderer");
            ui.separator();

            // Sample selector
            ui.label("Sample:");
            let sample_files = &ui_state.sample_files;
            egui::ComboBox::from_id_salt("sample_selector")
                .selected_text(&ui_state.selected_sample)
                .show_ui(ui, |ui| {
                    for sample in sample_files {
                        if ui.selectable_value(&mut ui_state.selected_sample, sample.clone(), sample).clicked() {
                            sample_to_load = Some(sample.clone());
                        }
                    }
                });

            ui.separator();

            // Layout algorithm selector
            ui.label("Layout:");
            egui::ComboBox::from_id_salt("layout_selector")
                .selected_text(&ui_state.layout_algorithm)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut ui_state.layout_algorithm, "GPU Force-Directed".to_string(), "GPU Force-Directed");
                    ui.selectable_value(&mut ui_state.layout_algorithm, "Grid 3D".to_string(), "Grid 3D");
                });

            ui.separator();

            // Control buttons
            if ui.button("Reset Layout").clicked() {
                reset_layout = true;
            }

            ui.separator();

            // Status
            if ui_state.loading {
                ui.spinner();
            }
            ui.label(&ui_state.status_message);
        });
    });

    // Improved Stats panel
    if ui_state.show_stats {
        egui::SidePanel::left("info_panel").resizable(false).show(ctx, |ui| {
            ui.heading("Graph Statistics");

            let (node_count, edge_count, layout_name) = ui_state.get_graph_stats(shared_state);

            // Display stats with better formatting
            ui.group(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label("Nodes:");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.strong(format!("{}", node_count));
                        });
                    });

                    ui.horizontal(|ui| {
                        ui.label("Edges:");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.strong(format!("{}", edge_count));
                        });
                    });

                    ui.horizontal(|ui| {
                        ui.label("Layout:");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.strong(&layout_name);
                        });
                    });

                    // Add graph density calculation
                    if node_count > 1 {
                        let max_edges = node_count * (node_count - 1) / 2;
                        let density = if max_edges > 0 {
                            edge_count as f32 / max_edges as f32 * 100.0
                        } else {
                            0.0
                        };

                        ui.horizontal(|ui| {
                            ui.label("Density:");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.strong(format!("{:.1}%", density));
                            });
                        });
                    }
                });
            });

            ui.separator();

            // Performance info
            ui.heading("Performance");
            ui.group(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label("Frame time:");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.strong("~16ms");
                        });
                    });

                    ui.horizontal(|ui| {
                        ui.label("Renderer:");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.strong("WebGPU");
                        });
                    });
                });
            });

            ui.separator();

            // Toggle to hide stats panel
            if ui.button("Hide Stats").clicked() {
                ui_state.show_stats = false;
            }
        });
    } else {
        // Small button to show stats panel again
        egui::Window::new("Show Stats")
            .resizable(false)
            .movable(false)
            .title_bar(false)
            .anchor(egui::Align2::LEFT_TOP, egui::Vec2::new(10.0, 50.0))
            .show(ctx, |ui| {
                if ui.button("📊 Stats").clicked() {
                    ui_state.show_stats = true;
                }
            });
    }

    (sample_to_load, reset_layout)
}
