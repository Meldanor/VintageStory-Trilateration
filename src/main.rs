use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    ops::{Add, Div, Mul, Sub},
    rc::Rc,
};

mod distance;

use eframe::egui::{self, RichText, Ui};

use crate::distance::TrilaterationSolution;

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

#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Add<Vec3> for Vec3 {
    type Output = Vec3;

    fn add(self, rhs: Vec3) -> Self::Output {
        Vec3 {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl Sub<Self> for Vec3 {
    type Output = Vec3;

    fn sub(self, rhs: Self) -> Self::Output {
        Vec3 {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

impl Mul<f64> for Vec3 {
    type Output = Vec3;

    fn mul(self, rhs: f64) -> Self::Output {
        Vec3 {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        }
    }
}

impl Mul<Self> for Vec3 {
    type Output = f64;

    fn mul(self, rhs: Self) -> Self::Output {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }
}

impl Div<f64> for Vec3 {
    type Output = Vec3;

    fn div(self, rhs: f64) -> Self::Output {
        Vec3 {
            x: self.x / rhs,
            y: self.y / rhs,
            z: self.z / rhs,
        }
    }
}

impl Vec3 {
    fn norm(self) -> f64 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    fn cross_product(self, rhs: Vec3) -> Self {
        Vec3 {
            x: self.y * rhs.z - self.z * rhs.y,
            y: self.z * rhs.x - self.x * rhs.z,
            z: self.x * rhs.y - self.y * rhs.x,
        }
    }

    fn distance(self, target: Vec3) -> f64 {
        return ((self.x - target.x).powi(2)
            + (self.y - target.y).powi(2)
            + (self.z - target.z).powi(2))
        .sqrt();
    }

    fn to_string(&self) -> String {
        let x = Vec3::round_to_half_digit(self.x);
        let y = Vec3::round_to_half_digit(self.y);
        let z = Vec3::round_to_half_digit(self.z);
        format!("X: {:.1} Y: {:.1} Z: {:.1}", x, y, z)
    }

    fn round_to_half_digit(val: f64) -> f64 {
        ((val * 2.).round()) / 2.
    }
}

#[derive(Debug, Clone)]
struct SingleMeasurement {
    position: Vec3,
    distance: f64,
}

#[derive(Default)]
struct Measurements {
    position: Vec3,
    distances: BTreeMap<String, i64>,
}

impl Measurements {
    pub fn single(&self, node_name: &String) -> Option<SingleMeasurement> {
        return self
            .distances
            .get(node_name)
            .filter(|distance| **distance != -1)
            .map(|distance| SingleMeasurement {
                distance: *distance as f64,
                position: self.position.clone(),
            });
    }
}

struct VintageTrilaterationState {
    new_node_name: String,
    node_types: Rc<RefCell<BTreeSet<String>>>,
    first_measurement: Measurements,
    second_measurement: Measurements,
    third_measurement: Measurements,
}

impl Default for VintageTrilaterationState {
    fn default() -> Self {
        Self {
            new_node_name: String::default(),
            node_types: Rc::new(RefCell::new(BTreeSet::default())),
            first_measurement: Measurements::default(),
            second_measurement: Measurements::default(),
            third_measurement: Measurements::default(),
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

fn measurement_colum(ui: &mut Ui, title: &str, measurement: &mut Measurements) {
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
                    let first_measurement = state.first_measurement.single(ele);
                    let second_measurement = state.second_measurement.single(ele);
                    let third_measurement = state.third_measurement.single(ele);
                    let label;
                    if first_measurement.is_none()
                        || second_measurement.is_none()
                        || third_measurement.is_none()
                    {
                        label = RichText::new("Measurement missing");
                    } else {
                        let first_measurement = first_measurement.unwrap();
                        let second_measurement = second_measurement.unwrap();
                        let third_measurement = third_measurement.unwrap();
                        match distance::trilaterate(
                            first_measurement,
                            second_measurement,
                            third_measurement,
                        ) {
                            TrilaterationSolution::None => label = RichText::new("No solution"),
                            TrilaterationSolution::One(solution) => {
                                label = RichText::new(solution.to_string())
                            }
                            TrilaterationSolution::Two(solution_1, solution_2) => {
                                label = RichText::new(format!(
                                    "{}\n{}",
                                    solution_1.to_string(),
                                    solution_2.to_string()
                                ))
                            }
                        }
                    }

                    ui.label(label);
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
