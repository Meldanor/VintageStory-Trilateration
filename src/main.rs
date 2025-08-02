use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};

use eframe::egui::{self, RichText, Ui};

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 400.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Vintage Trilateration",
        options,
        Box::new(|_cc| Ok(Box::<VintageTrilaterationState>::default())),
    )
}

#[derive(Default)]
struct Vec3 {
    x: i64,
    y: i64,
    z: i64,
}

#[derive(Default)]
struct Measurement {
    position: Vec3,
    distances: BTreeMap<String, i64>,
}

struct VintageTrilaterationState {
    new_node_name: String,
    node_types: Rc<RefCell<BTreeSet<String>>>,
    first_measurement: Measurement,
    second_measurement: Measurement,
    third_measurement: Measurement,
}

impl Default for VintageTrilaterationState {
    fn default() -> Self {
        Self {
            new_node_name: String::default(),
            node_types: Rc::new(RefCell::new(BTreeSet::default())),
            first_measurement: Measurement::default(),
            second_measurement: Measurement::default(),
            third_measurement: Measurement::default(),
        }
    }
}

impl eframe::App for VintageTrilaterationState {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label(RichText::new("Vintage Trilateration").heading().size(32.));

            ui.add_space(16.);
            ui.columns_const(|[column_1, column_2, column_3, column_4]| {
                measurement_colum(column_1, "Left", &mut self.first_measurement);
                measurement_colum(column_2, "Self", &mut self.second_measurement);
                measurement_colum(column_3, "Right", &mut self.third_measurement);
                result_column(column_4, self);
            });
        });
    }
}

fn measurement_colum(ui: &mut Ui, title: &str, measurement: &mut Measurement) {
    ui.vertical(|ui| {
        ui.label(RichText::new(title).underline().size(24.));
        ui.add_space(8.);
        ui.label(RichText::new("Position").size(16.));
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut measurement.position.x).prefix("X: "));
            ui.add(egui::DragValue::new(&mut measurement.position.y).prefix("Y: "));
            ui.add(egui::DragValue::new(&mut measurement.position.z).prefix("Z: "));
        });
        ui.separator();
        ui.label(RichText::new("Distances").size(16.));
        egui::Grid::new(format!("{}-distancegrid", title,))
            .num_columns(2)
            .spacing([40.0, 4.0])
            .striped(true)
            .show(ui, |ui| {
                for ele in measurement.distances.iter_mut() {
                    ui.label(ele.0);
                    ui.add(egui::DragValue::new(ele.1).range(-1..=128));
                    ui.end_row();
                }
            });
    });
}

fn result_column(ui: &mut Ui, state: &mut VintageTrilaterationState) {
    ui.vertical(|ui| {
        ui.label(RichText::new("Result").underline().size(24.));
        ui.add_space(8.);

        // TODO: Replace with dropdown and fixed values
        let response = ui.text_edit_singleline(&mut state.new_node_name);
        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            let new_node_name = state.new_node_name.clone();
            state.node_types.borrow_mut().insert(new_node_name.clone());
            state
                .first_measurement
                .distances
                .insert(new_node_name.clone(), -1);
            state
                .second_measurement
                .distances
                .insert(new_node_name.clone(), -1);
            state
                .third_measurement
                .distances
                .insert(new_node_name.clone(), -1);
            state.new_node_name = String::default();
            response.request_focus();
        }
        ui.add_space(20.);
        ui.separator();
        ui.label(RichText::new("Distances").size(16.));
        egui::Grid::new("result-distance-grid")
            .num_columns(3)
            .spacing([40.0, 4.0])
            .striped(true)
            .show(ui, |ui| {
                let mut b = Vec::new();
                for ele in state.node_types.borrow().iter() {
                    ui.label(ele.clone());
                    // TODO: Calculate the directions and display them here
                    ui.label(RichText::new(format!("{} {} {}", 1, 1, 1)));
                    if ui.button("-").clicked() {
                        b.push(ele.clone());
                    }
                    ui.end_row();
                }
                for ele in b.iter() {
                    state.node_types.borrow_mut().remove(ele);
                    state.first_measurement.distances.remove(ele);
                    state.second_measurement.distances.remove(ele);
                    state.third_measurement.distances.remove(ele);
                }
            });
    });
}
