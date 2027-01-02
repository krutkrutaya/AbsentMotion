//! Interactive onboarding tutorial step engine and progress tracking.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TutorialStep {
    pub id: &'static str,
    pub title: &'static str,
    pub body: &'static str,
    pub anchor_id: &'static str,
}

pub const ONBOARDING_STEPS: &[TutorialStep] = &[
    TutorialStep {
        id: "welcome",
        title: "Welcome to AbsentMotion",
        body: "Create vector motion graphics, keyframe animations, and export crisp video.",
        anchor_id: "viewport.canvas",
    },
    TutorialStep {
        id: "add_layer",
        title: "Add a Layer",
        body: "Tap the + button to insert shapes, text, images, audio, or null objects.",
        anchor_id: "toolbar.add_layer",
    },
    TutorialStep {
        id: "keyframes",
        title: "Animate with Keyframes",
        body:
            "Move the playhead on the timeline and press K to record transform or color keyframes.",
        anchor_id: "timeline.keyframe_btn",
    },
    TutorialStep {
        id: "effects",
        title: "Apply Effects",
        body: "Open the Effect Browser to search blur, glow, distortion, and color grading passes.",
        anchor_id: "panel.effects",
    },
    TutorialStep {
        id: "export",
        title: "Export Your Project",
        body: "Choose MP4, MOV, WebM, GIF, or PNG sequence and render at up to 4K 60fps.",
        anchor_id: "topbar.export",
    },
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TutorialState {
    steps: Vec<TutorialStep>,
    index: usize,
    completed: bool,
    dismissed: bool,
}

impl Default for TutorialState {
    fn default() -> Self {
        Self {
            steps: ONBOARDING_STEPS.to_vec(),
            index: 0,
            completed: false,
            dismissed: false,
        }
    }
}

impl TutorialState {
    pub fn current(&self) -> Option<&TutorialStep> {
        if self.completed || self.dismissed {
            return None;
        }
        self.steps.get(self.index)
    }

    pub fn progress_fraction(&self) -> f32 {
        if self.steps.is_empty() || self.completed {
            return 1.0;
        }
        ((self.index + 1) as f32 / self.steps.len() as f32).clamp(0.0, 1.0)
    }

    pub fn next(&mut self) -> bool {
        if self.completed || self.dismissed {
            return false;
        }
        if self.index + 1 >= self.steps.len() {
            self.completed = true;
            return false;
        }
        self.index += 1;
        true
    }

    pub fn prev(&mut self) -> bool {
        if self.index == 0 || self.dismissed {
            return false;
        }
        self.completed = false;
        self.index -= 1;
        true
    }

    pub fn dismiss(&mut self) {
        self.dismissed = true;
    }

    pub fn restart(&mut self) {
        self.index = 0;
        self.completed = false;
        self.dismissed = false;
    }

    pub fn is_finished(&self) -> bool {
        self.completed || self.dismissed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tutorial_walks_forward_backward_and_completes() {
        let mut t = TutorialState::default();
        assert_eq!(t.current().unwrap().id, "welcome");
        assert!(!t.prev());
        while t.next() {}
        assert!(t.is_finished());
        assert_eq!(t.progress_fraction(), 1.0);
        t.restart();
        assert_eq!(t.current().unwrap().id, "welcome");
    }
}
