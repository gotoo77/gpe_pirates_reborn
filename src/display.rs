//! Logical render resolution. The world keeps its 960 x 540 coordinate space
//! and camera extent; the selected resolution sets the pixel size used to draw
//! it (and therefore the physical size of interface text and sprites).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RenderResolution {
    Hd720,
    #[default]
    Hd1080,
    Hd1440,
}

impl RenderResolution {
    pub const ALL: [Self; 3] = [Self::Hd720, Self::Hd1080, Self::Hd1440];

    pub const fn width(self) -> u32 {
        match self {
            Self::Hd720 => 1280,
            Self::Hd1080 => 1920,
            Self::Hd1440 => 2560,
        }
    }

    pub const fn height(self) -> u32 {
        match self {
            Self::Hd720 => 720,
            Self::Hd1080 => 1080,
            Self::Hd1440 => 1440,
        }
    }

    pub const fn size(self) -> (u32, u32) {
        (self.width(), self.height())
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Hd720 => "720p",
            Self::Hd1080 => "1080p",
            Self::Hd1440 => "1440p",
        }
    }

    pub const fn detail(self) -> &'static str {
        match self {
            Self::Hd720 => "1280 × 720",
            Self::Hd1080 => "1920 × 1080",
            Self::Hd1440 => "2560 × 1440",
        }
    }

    pub const fn index(self) -> usize {
        match self {
            Self::Hd720 => 0,
            Self::Hd1080 => 1,
            Self::Hd1440 => 2,
        }
    }

    pub const fn from_index(index: usize) -> Self {
        match index {
            0 => Self::Hd720,
            2 => Self::Hd1440,
            _ => Self::Hd1080,
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|resolution| resolution.label() == name.trim())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolutions_keep_the_16_9_ratio_and_round_trip() {
        for resolution in RenderResolution::ALL {
            let (w, h) = resolution.size();
            assert_eq!(w * 9, h * 16);
            assert_eq!(RenderResolution::from_index(resolution.index()), resolution);
            assert_eq!(
                RenderResolution::from_name(resolution.label()),
                Some(resolution)
            );
        }
        assert_eq!(RenderResolution::default(), RenderResolution::Hd1080);
        assert_eq!(RenderResolution::Hd1080.size(), (1920, 1080));
        assert_eq!(RenderResolution::Hd1440.size(), (2560, 1440));
    }
}
