use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Versioned, editable creative plan. A storyboard is planning data, not a claim
/// that media has already been generated.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Storyboard {
    pub schema_version: String,
    pub id: String,
    pub title: String,
    pub visual_style: VisualStyle,
    pub scenes: Vec<Scene>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VisualStyle {
    /// Examples: cinematic_realism, anime_2d, cartoon_2d, stylized_3d.
    pub preset: String,
    pub description: String,
    pub aspect_ratio: String,
    pub language: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Scene {
    pub id: String,
    pub heading: String,
    pub location: String,
    pub time_of_day: String,
    pub summary: String,
    pub shots: Vec<Shot>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Shot {
    pub id: String,
    pub duration_seconds: f64,
    pub framing: String,
    pub camera_movement: CameraMovement,
    pub visual_prompt: String,
    pub negative_prompt: String,
    pub action: String,
    pub dialogue: Vec<DialogueLine>,
    pub sound_cues: Vec<SoundCue>,
    pub character_ids: Vec<String>,
    pub reference_asset_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CameraMovement {
    Static,
    PanLeft,
    PanRight,
    TiltUp,
    TiltDown,
    PushIn,
    PullOut,
    Tracking,
    Orbit,
    Handheld,
    Aerial,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DialogueLine {
    pub speaker: String,
    pub text: String,
    /// Offset from the beginning of this shot, in seconds.
    pub start_seconds: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SoundCue {
    pub kind: SoundCueKind,
    pub description: String,
    pub start_seconds: f64,
    pub duration_seconds: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SoundCueKind {
    Dialogue,
    VoiceOver,
    Music,
    Ambience,
    Foley,
    Effect,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StoryboardValidationError {
    EmptyField(&'static str),
    UnsupportedSchemaVersion(String),
    DuplicateId(String),
    NoScenes,
    NoShots(String),
    InvalidDuration(String),
    CueOutsideShot(String),
    InvalidAspectRatio(String),
}

impl Storyboard {
    pub fn validate(&self) -> Result<(), Vec<StoryboardValidationError>> {
        let mut errors = Vec::new();
        if self.schema_version != "capsut.storyboard.v1" {
            errors.push(StoryboardValidationError::UnsupportedSchemaVersion(self.schema_version.clone()));
        }
        if self.id.trim().is_empty() {
            errors.push(StoryboardValidationError::EmptyField("storyboard id"));
        }
        if self.title.trim().is_empty() {
            errors.push(StoryboardValidationError::EmptyField("storyboard title"));
        }
        if self.visual_style.preset.trim().is_empty()
            || self.visual_style.description.trim().is_empty()
            || self.visual_style.language.trim().is_empty()
        {
            errors.push(StoryboardValidationError::EmptyField("visual style"));
        }
        if !matches!(self.visual_style.aspect_ratio.as_str(), "16:9" | "9:16" | "1:1" | "4:3" | "3:2" | "2.39:1") {
            errors.push(StoryboardValidationError::InvalidAspectRatio(self.visual_style.aspect_ratio.clone()));
        }
        if self.scenes.is_empty() {
            errors.push(StoryboardValidationError::NoScenes);
        }

        let mut ids = HashSet::new();
        if !ids.insert(self.id.as_str()) {
            errors.push(StoryboardValidationError::DuplicateId(self.id.clone()));
        }
        for scene in &self.scenes {
            if scene.id.trim().is_empty() || scene.heading.trim().is_empty() {
                errors.push(StoryboardValidationError::EmptyField("scene id or heading"));
            }
            if !ids.insert(scene.id.as_str()) {
                errors.push(StoryboardValidationError::DuplicateId(scene.id.clone()));
            }
            if scene.shots.is_empty() {
                errors.push(StoryboardValidationError::NoShots(scene.id.clone()));
            }
            for shot in &scene.shots {
                if shot.id.trim().is_empty() {
                    errors.push(StoryboardValidationError::EmptyField("shot id"));
                }
                if !ids.insert(shot.id.as_str()) {
                    errors.push(StoryboardValidationError::DuplicateId(shot.id.clone()));
                }
                if !shot.duration_seconds.is_finite()
                    || shot.duration_seconds <= 0.0
                    || shot.duration_seconds > 600.0
                {
                    errors.push(StoryboardValidationError::InvalidDuration(shot.id.clone()));
                    continue;
                }
                if shot.visual_prompt.trim().is_empty() {
                    errors.push(StoryboardValidationError::EmptyField("shot visual_prompt"));
                }
                for line in &shot.dialogue {
                    if !line.start_seconds.is_finite()
                        || line.start_seconds < 0.0
                        || line.start_seconds > shot.duration_seconds
                    {
                        errors.push(StoryboardValidationError::CueOutsideShot(shot.id.clone()));
                    }
                }
                for cue in &shot.sound_cues {
                    let invalid_start = !cue.start_seconds.is_finite()
                        || cue.start_seconds < 0.0
                        || cue.start_seconds > shot.duration_seconds;
                    let invalid_duration = cue.duration_seconds.is_some_and(|duration| {
                        !duration.is_finite() || duration <= 0.0 || cue.start_seconds + duration > shot.duration_seconds
                    });
                    if invalid_start || invalid_duration {
                        errors.push(StoryboardValidationError::CueOutsideShot(shot.id.clone()));
                    }
                }
            }
        }
        if errors.is_empty() { Ok(()) } else { Err(errors) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Storyboard {
        Storyboard {
            schema_version: "capsut.storyboard.v1".into(),
            id: "story-1".into(),
            title: "The First Light".into(),
            visual_style: VisualStyle {
                preset: "anime_2d".into(),
                description: "Cinematic hand-painted anime".into(),
                aspect_ratio: "16:9".into(),
                language: "ar".into(),
            },
            scenes: vec![Scene {
                id: "scene-1".into(),
                heading: "EXT. OLD CITY - DAWN".into(),
                location: "Old city".into(),
                time_of_day: "dawn".into(),
                summary: "The city wakes up.".into(),
                shots: vec![Shot {
                    id: "shot-1".into(),
                    duration_seconds: 6.0,
                    framing: "wide".into(),
                    camera_movement: CameraMovement::PushIn,
                    visual_prompt: "A cinematic wide shot of an old city at dawn".into(),
                    negative_prompt: "text, watermark".into(),
                    action: "The first lights turn on.".into(),
                    dialogue: vec![DialogueLine {
                        speaker: "Narrator".into(),
                        text: "A new day begins.".into(),
                        start_seconds: 1.0,
                    }],
                    sound_cues: vec![SoundCue {
                        kind: SoundCueKind::Ambience,
                        description: "Soft morning city ambience".into(),
                        start_seconds: 0.0,
                        duration_seconds: Some(6.0),
                    }],
                    character_ids: vec![],
                    reference_asset_ids: vec![],
                }],
            }],
        }
    }

    #[test]
    fn valid_storyboard_passes() {
        assert!(fixture().validate().is_ok());
    }

    #[test]
    fn duplicate_scene_or_shot_ids_fail() {
        let mut storyboard = fixture();
        storyboard.scenes[0].shots[0].id = storyboard.scenes[0].id.clone();
        assert!(storyboard.validate().is_err());
    }

    #[test]
    fn dialogue_outside_shot_fails() {
        let mut storyboard = fixture();
        storyboard.scenes[0].shots[0].dialogue[0].start_seconds = 7.0;
        assert!(storyboard.validate().is_err());
    }

    #[test]
    fn non_finite_or_zero_duration_fails() {
        let mut storyboard = fixture();
        storyboard.scenes[0].shots[0].duration_seconds = 0.0;
        assert!(storyboard.validate().is_err());
    }

    #[test]
    fn invalid_aspect_ratio_fails() {
        let mut storyboard = fixture();
        storyboard.visual_style.aspect_ratio = "freeform".into();
        assert!(storyboard.validate().is_err());
    }
}
