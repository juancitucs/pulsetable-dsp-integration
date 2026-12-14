//! Interfaz VIZIA del plugin: forma de onda del pulso y parámetros.

use crate::PulsetableParams;
use nih_plug::prelude::Editor;
use nih_plug_vizia::vizia::prelude::*;
use nih_plug_vizia::vizia::vg;
use nih_plug_vizia::widgets::*;
use nih_plug_vizia::{assets, create_vizia_editor, ViziaState, ViziaTheming};
use std::sync::Arc;

#[derive(Lens)]
pub(crate) struct Data {
    pub params: Arc<PulsetableParams>,
}

impl Model for Data {}

/// Vista personalizada que dibuja la tabla de pulsos cargada.
pub struct PulseScope {
    table: Arc<[f32]>,
}

impl PulseScope {
    fn new(cx: &mut Context, table: Arc<[f32]>) -> Handle<'_, Self> {
        Self { table }.build(cx, |_cx| ())
    }
}

impl View for PulseScope {
    fn element(&self) -> Option<&'static str> {
        Some("pulse-scope")
    }

    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let bounds = cx.bounds();
        if bounds.w <= 0.0 || bounds.h <= 0.0 || self.table.len() < 2 {
            return;
        }
        let paint = vg::Paint::color(vg::Color::rgbaf(0.35, 0.85, 0.65, 1.0))
            .with_line_width(2.0 * cx.scale_factor());
        let mut path = vg::Path::new();
        let last = self.table.len() - 1;
        for (index, &sample) in self.table.iter().enumerate() {
            let x = bounds.x + (index as f32 / last as f32) * bounds.w;
            let y = bounds.y + bounds.h * 0.5 - sample * bounds.h * 0.45;
            if index == 0 {
                path.move_to(x, y);
            } else {
                path.line_to(x, y);
            }
        }
        canvas.stroke_path(&path, &paint);
    }
}

pub(crate) fn default_state() -> Arc<ViziaState> {
    ViziaState::new(|| (420, 300))
}

pub(crate) fn create(
    params: Arc<PulsetableParams>,
    table: Arc<[f32]>,
    editor_state: Arc<ViziaState>,
) -> Option<Box<dyn Editor>> {
    create_vizia_editor(editor_state, ViziaTheming::Custom, move |cx, _| {
        assets::register_noto_sans_light(cx);
        assets::register_noto_sans_thin(cx);

        Data {
            params: params.clone(),
        }
        .build(cx);

        VStack::new(cx, |cx| {
            Label::new(cx, "Pulsetable DSP")
                .font_family(vec![FamilyOwned::Name(String::from(assets::NOTO_SANS))])
                .font_weight(FontWeightKeyword::Thin)
                .font_size(26.0)
                .height(Pixels(42.0));

            Label::new(cx, "Pulso cargado");
            PulseScope::new(cx, table.clone())
                .height(Pixels(110.0))
                .background_color(Color::rgb(24, 32, 36))
                .border_width(Pixels(1.0))
                .border_color(Color::rgb(90, 110, 115));

            Label::new(cx, "Frecuencia fundamental").top(Pixels(10.0));
            ParamSlider::new(cx, Data::params, |params| &params.frequency);

            Label::new(cx, "Ganancia").top(Pixels(10.0));
            ParamSlider::new(cx, Data::params, |params| &params.gain);
        })
        .child_left(Pixels(16.0))
        .child_right(Pixels(16.0))
        .row_between(Pixels(2.0));

        ResizeHandle::new(cx);
    })
}
