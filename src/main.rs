use eframe::egui;
use egui_plot::{HoverPosition, Legend, Line, Plot, PlotPoint, PlotPoints};

use std::f64::consts::TAU;

fn main() -> eframe::Result {
    let into_fmt = |x: &[f64], y: &[f64]| -> Vec<PlotPoint> {
        x.iter()
            .cloned()
            .zip(y.iter().cloned())
            .map(|(x, y)| PlotPoint::new(x, y))
            .collect()
    };
    /*let mut reader = hound::WavReader::open("sound1.wav").unwrap();
    let samples: Vec<_> = reader
        .samples::<i16>()
        .map(|v| v.unwrap() as f64 / i16::MAX as f64)
        .collect();
    let sample_wl = 1.0 / reader.spec().sample_rate as f64;
    let x = (0..samples.len()).map(|i| i as f64 * sample_wl);
    let y = samples;
    let sample_num = reader.spec().sample_rate as usize / 100;
    let points: Vec<[f64; 2]> = x.zip(y.iter().cloned()).map(|(x, y)| [x, y]).take(sample_num).collect();*/

    const N: usize = 10000;
    let domain = 30.0;
    let x: Vec<f64> = (0..N).map(|i| i as f64 / N as f64 * domain).collect();
    //let y: Vec<f64> = x.iter().map(|x| (TAU * x / 5.0).sin()).collect();
    let y: Vec<f64> = x
        .iter()
        .map(|x| (TAU * x * 5.0).sin() + (TAU * x * 2.0).cos())
        .collect();

    // DFT
    let f: Vec<_> = (0..N).into_iter().map(|k| k as f64 / domain).collect();
    let gf = dft_r(&y);
    let gfi = dft_i(&y);

    let points = into_fmt(&x, &y);
    let freq = into_fmt(&f, &gf);
    let freqi = into_fmt(&f, &gfi);
    let gfm: Vec<_> = gf
        .into_iter()
        .zip(gfi)
        .map(|(r, i)| (r * r + i * i).sqrt())
        .collect();
    let freqm = into_fmt(&f, &gfm);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_resizable(true),
        ..Default::default()
    };
    eframe::run_native(
        "FT playground",
        options,
        Box::new(|_| Ok(Box::new(App::new(points, freq, freqi, freqm)))),
    )
}

fn dft_r(i: &[f64]) -> Vec<f64> {
    let n = i.len();
    let inv_n = 1.0 / n as f64;
    let mut out = Vec::new();
    for k in 0..n {
        let mut s = 0.0;
        for (t, it) in i.iter().enumerate() {
            let e = (TAU * k as f64 * inv_n * t as f64).cos();
            s += it * e;
        }
        out.push(s);
    }
    out
}

fn dft_i(i: &[f64]) -> Vec<f64> {
    let n = i.len();
    let inv_n = 1.0 / n as f64;
    let mut out = Vec::new();
    for k in 0..n {
        let mut s = 0.0;
        for (t, it) in i.iter().enumerate() {
            s += it * (-TAU * k as f64 * inv_n * t as f64).sin();
        }
        out.push(s);
    }
    out
}

struct App {
    points: Vec<PlotPoint>,
    freq: Vec<PlotPoint>,
    freqi: Vec<PlotPoint>,
    freqm: Vec<PlotPoint>,
}
impl App {
    pub fn new(
        points: Vec<PlotPoint>,
        freq: Vec<PlotPoint>,
        freqi: Vec<PlotPoint>,
        freqm: Vec<PlotPoint>,
    ) -> Self {
        Self {
            points,
            freq,
            freqi,
            freqm,
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            let label_formatter = |pos: &HoverPosition| match pos {
                HoverPosition::NearDataPoint { position, .. } => {
                    Some(format!("({:.2}, {:.2})", position.x, position.y))
                }
                _ => None,
            };
            ui.columns(2, |cols| {
                cols[0].label("raw signal");
                Plot::new("sound")
                    .label_formatter(label_formatter)
                    .show(&mut cols[0], |plot_ui| {
                        plot_ui.line(Line::new("some line", PlotPoints::Borrowed(&self.points)))
                    });
                cols[1].label("DFT");
                Plot::new("sound2")
                    .label_formatter(label_formatter)
                    .legend(Legend::default())
                    .show(&mut cols[1], |plot_ui| {
                        plot_ui.line(Line::new("Real", PlotPoints::Borrowed(&self.freq)));
                        plot_ui.line(Line::new("Imaginary", PlotPoints::Borrowed(&self.freqi)));
                        plot_ui.line(Line::new("Magnitude", PlotPoints::Borrowed(&self.freqm)));
                    });
            });
        });
    }
}
