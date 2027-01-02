use crate::contracts::{AudienceSnapshot, CanvasSize, ProjectionFrame};

#[test]
fn raw_mode_changes_invalidate_even_when_dimensions_repeat() {
    let mode = DisplayMode {
        width: 2400,
        height: 1800,
        scale: 2.,
    };
    let mut frames = FrameState::new(mode);
    let s = crate::presentation::Session::default();
    for (generation, next) in [
        mode,
        DisplayMode { scale: 1., ..mode },
        DisplayMode {
            width: 1200,
            height: 900,
            scale: 1.,
        },
        mode,
    ]
    .into_iter()
    .enumerate()
    {
        frames.update_mode(next);
        assert!(frames.acknowledged.is_none());
        let token = frames.frame(s.audience(), None).unwrap().token;
        assert_eq!(
            token,
            format!(
                "0:{generation}:{}x{}",
                next.canvas().width,
                next.canvas().height
            )
        );
        for _ in 0..2 {
            assert!(frames.frame(s.audience(), Some(&token)).is_none());
            frames.update_mode(next);
            assert_eq!(frames.acknowledged.as_deref(), Some("0"));
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayMode {
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}

impl DisplayMode {
    pub fn canvas(self) -> CanvasSize {
        let logical = |pixels: u32| ((f64::from(pixels) / self.scale).round() as u32).max(1);
        CanvasSize {
            width: logical(self.width),
            height: logical(self.height),
        }
    }
}

pub struct FrameState {
    pub acknowledged: Option<String>,
    pub mode: DisplayMode,
    mode_revision: u64,
}

impl FrameState {
    pub fn new(mode: DisplayMode) -> Self {
        Self {
            mode,
            acknowledged: None,
            mode_revision: 0,
        }
    }
    pub fn update_mode(&mut self, mode: DisplayMode) {
        if self.mode != mode {
            self.mode = mode;
            self.mode_revision += 1;
            self.acknowledged = None;
        }
    }

    pub fn frame(
        &mut self,
        snapshot: AudienceSnapshot,
        shown: Option<&str>,
    ) -> Option<ProjectionFrame> {
        let canvas = self.mode.canvas();
        let token = format!(
            "{}:{}:{}x{}",
            snapshot.revision, self.mode_revision, canvas.width, canvas.height
        );
        if shown == Some(token.as_str()) {
            self.acknowledged = Some(snapshot.revision);
            None
        } else {
            Some(ProjectionFrame {
                snapshot,
                canvas,
                token,
            })
        }
    }
}
