//! Whether a screenshot shows what the accessibility tree says is showing.
//!
//! The tree is made by the toolkit from its widgets and not from what it drew, so every
//! other comparison would pass over a window that is one white area. This one cannot say
//! that a control looks right; it says that something was drawn where the control is.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use super::accessibility::{AccessibleExtents, AccessibleNode};
use super::report::{ComparisonOutcome, quoted_list};

/// What is drawn around the window's own content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowFrameKind {
    /// Nothing: the app draws its own header bar.
    DrawnByTheApp,
    /// A title bar above it, which the compositor draws and the app's tree does not have.
    TitleBarOfTheCompositor,
}

/// A decoded screenshot, eight bits to a channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Screenshot {
    width: i32,
    height: i32,
    channels: usize,
    samples: Vec<u8>,
}

/// How far apart two samples of one area may be before it has something in it. Above
/// nothing, since a background may be a gradient.
const FLAT_WITHIN: u8 = 12;

impl Screenshot {
    pub fn read(path: &Path) -> Result<Self, String> {
        let not_read = |problem: String| format!("{}: {problem}; session.log beside it says why", path.display());
        let file = File::open(path).map_err(|error| not_read(error.to_string()))?;
        let mut decoder = png::Decoder::new(BufReader::new(file));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = decoder.read_info().map_err(|error| not_read(error.to_string()))?;
        let size = reader.output_buffer_size().ok_or_else(|| not_read("the picture is too large".to_owned()))?;
        let mut samples = vec![0; size];
        let frame = reader.next_frame(&mut samples).map_err(|error| not_read(error.to_string()))?;
        samples.truncate(frame.buffer_size());
        Ok(Self { width: frame.width as i32, height: frame.height as i32, channels: frame.color_type.samples(), samples })
    }

    /// Its width and height.
    pub const fn size(&self) -> (i32, i32) {
        (self.width, self.height)
    }

    /// Whether the lines from `top` to `bottom` are the same in both. `None`: the pictures are not of one size, or have no such lines.
    pub fn is_the_same_across(&self, other: &Self, top: i32, bottom: i32) -> Option<bool> {
        if (self.width, self.height, self.channels) != (other.width, other.height, other.channels) || top < 0 || bottom > self.height {
            return None;
        }
        let row_length = self.width as usize * self.channels;
        let lines = top as usize * row_length..bottom as usize * row_length;
        Some(self.samples[lines.clone()] == other.samples[lines])
    }

    /// Whether nothing is drawn in an area; `None` if no part of it is in the picture.
    fn is_flat(&self, area: AccessibleExtents) -> Option<bool> {
        let (left, right) = (area.x.max(0), (area.x + area.width).min(self.width));
        let (top, bottom) = (area.y.max(0), (area.y + area.height).min(self.height));
        if left >= right || top >= bottom {
            return None;
        }
        let row_length = self.width as usize * self.channels;
        let is_flat = (0..self.channels).all(|channel| {
            let samples = (top..bottom).flat_map(|y| (left..right).map(move |x| y as usize * row_length + x as usize * self.channels + channel)).map(|at| self.samples[at]);
            let (least, most) = samples.fold((u8::MAX, u8::MIN), |(least, most), sample| (least.min(sample), most.max(sample)));
            most - least <= FLAT_WITHIN
        });
        Some(is_flat)
    }
}

/// The roles of what has words or a picture of its own, on either toolkit.
fn draws_something(node: &AccessibleNode) -> bool {
    matches!(node.role.as_str(), "label" | "button" | "toggle button" | "push button menu" | "table column header" | "table cell")
}

/// Holds a screenshot of the window against the window in the tree.
pub fn compare_screenshot(screenshot: &Screenshot, window: &AccessibleNode, frame: WindowFrameKind) -> Result<ComparisonOutcome, String> {
    let extents = window.extents.ok_or("the accessibility tree does not say how large the window is")?;
    let above = screenshot.height - extents.height;
    let mut differences = Vec::new();
    let is_the_window = screenshot.width == extents.width
        && match frame {
            WindowFrameKind::DrawnByTheApp => above == 0,
            WindowFrameKind::TitleBarOfTheCompositor => above > 0,
        };
    if !is_the_window {
        let wanted = match frame {
            WindowFrameKind::DrawnByTheApp => "the picture should be as large",
            WindowFrameKind::TitleBarOfTheCompositor => "the picture should be as wide, and higher by a title bar",
        };
        return Ok(ComparisonOutcome::Differs(vec![format!(
            "the window is {} × {}, and {wanted}; it is {} × {}. Either it shows something else, or the frame around the window is missing",
            extents.width, extents.height, screenshot.width, screenshot.height
        )]));
    }

    let mut drawn = 0;
    let mut not_drawn = Vec::new();
    for node in window.walk().filter(|node| node.is_showing() && !node.name.is_empty() && draws_something(node)) {
        let Some(area) = node.extents else { continue };
        match screenshot.is_flat(AccessibleExtents { y: area.y + above, ..area }) {
            Some(false) => drawn += 1,
            Some(true) => not_drawn.push(node.name.clone()),
            None => {}
        }
    }
    if drawn == 0 && not_drawn.is_empty() {
        return Err("the accessibility tree has no label or button in the window, so there is nothing to look for in the picture".to_owned());
    }
    if !not_drawn.is_empty() {
        differences.push(format!("the accessibility tree has {} in the window, and the picture has one flat colour there", quoted_list(&not_drawn)));
    }
    Ok(ComparisonOutcome::of(differences, || format!("{} × {}, with something drawn in each of {drawn} places where the tree has words", screenshot.width, screenshot.height)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A window of 40 × 20 with one button, and a picture of it where `drawn` is dark.
    fn compare(height: i32, drawn: &[(i32, i32)], frame: WindowFrameKind) -> ComparisonOutcome {
        let mut samples = vec![255; 40 * height as usize];
        for (x, y) in drawn {
            samples[(y * 40 + x) as usize] = 0;
        }
        let button = AccessibleNode {
            role: "button".to_owned(),
            name: "Open".to_owned(),
            extents: Some(AccessibleExtents { x: 0, y: 0, width: 10, height: 10 }),
            ..AccessibleNode::default()
        };
        let window = AccessibleNode { extents: Some(AccessibleExtents { x: 0, y: 0, width: 40, height: 20 }), children: vec![button].into(), ..AccessibleNode::default() };
        compare_screenshot(&Screenshot { width: 40, height, channels: 1, samples }, &window, frame).expect("there is a button to look for")
    }

    #[test]
    fn something_drawn_elsewhere_is_not_the_button() {
        use ComparisonOutcome::{Differs, Pass};
        use WindowFrameKind::{DrawnByTheApp, TitleBarOfTheCompositor};

        assert!(matches!(compare(20, &[(5, 5)], DrawnByTheApp), Pass(_)));
        for picture in [compare(20, &[], DrawnByTheApp), compare(20, &[(30, 5)], DrawnByTheApp), compare(26, &[(5, 3)], TitleBarOfTheCompositor)] {
            let Differs(said) = &picture else { panic!("{picture:?}") };
            assert!(said[0].contains("“Open”"), "{said:?}");
        }
        assert!(matches!(compare(26, &[(5, 8)], TitleBarOfTheCompositor), Pass(_)));
    }

    #[test]
    fn a_picture_of_another_size_is_of_something_else() {
        let undecorated = compare(20, &[(5, 5)], WindowFrameKind::TitleBarOfTheCompositor);
        assert!(format!("{undecorated:?}").contains("higher by a title bar"), "{undecorated:?}");
        assert!(matches!(compare(30, &[(5, 15)], WindowFrameKind::DrawnByTheApp), ComparisonOutcome::Differs(_)));
    }
}
