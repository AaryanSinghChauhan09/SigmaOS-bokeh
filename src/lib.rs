#![forbid(unsafe_code)]
//! SigmaOS Bokeh integration: interactive plot management.
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BokehError {
    #[error("plot not found: {0}")]
    PlotNotFound(String),
    #[error("invalid data source: {0}")]
    InvalidDataSource(String),
    #[error("duplicate glyph: {0}")]
    DuplicateGlyph(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum GlyphType {
    Line,
    Circle,
    Bar,
    Patch,
    Quad,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BokehGlyph {
    pub id: String,
    pub glyph_type: GlyphType,
    pub color: String,
}
impl BokehGlyph {
    pub fn new(id: &str, glyph_type: GlyphType, color: &str) -> Self {
        Self {
            id: id.into(),
            glyph_type,
            color: color.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BokehPlot {
    pub id: String,
    pub title: String,
    pub data_source: String,
    pub glyphs: Vec<BokehGlyph>,
    pub width: u32,
    pub height: u32,
}
impl BokehPlot {
    pub fn new(id: &str, title: &str, data_source: &str) -> Result<Self, BokehError> {
        if data_source.is_empty() {
            return Err(BokehError::InvalidDataSource(
                "data_source cannot be empty".into(),
            ));
        }
        Ok(Self {
            id: id.into(),
            title: title.into(),
            data_source: data_source.into(),
            glyphs: vec![],
            width: 800,
            height: 400,
        })
    }
    pub fn add_glyph(&mut self, g: BokehGlyph) -> Result<(), BokehError> {
        if self.glyphs.iter().any(|x| x.id == g.id) {
            return Err(BokehError::DuplicateGlyph(g.id));
        }
        self.glyphs.push(g);
        Ok(())
    }
    pub fn with_dimensions(mut self, w: u32, h: u32) -> Self {
        self.width = w;
        self.height = h;
        self
    }
}

pub struct BokehManager {
    plots: Vec<BokehPlot>,
}
impl BokehManager {
    pub fn new() -> Self {
        Self { plots: vec![] }
    }
    pub fn add_plot(&mut self, p: BokehPlot) {
        self.plots.push(p);
    }
    pub fn get_plot(&self, id: &str) -> Result<&BokehPlot, BokehError> {
        self.plots
            .iter()
            .find(|p| p.id == id)
            .ok_or_else(|| BokehError::PlotNotFound(id.into()))
    }
}
impl Default for BokehManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_create_plot_with_glyph_aaa() {
        // Arrange
        let mut mgr = BokehManager::new();
        let mut p = BokehPlot::new("p1", "Time Series", "data/ts.csv").unwrap();
        // Act
        p.add_glyph(BokehGlyph::new("g1", GlyphType::Line, "#1f77b4"))
            .unwrap();
        mgr.add_plot(p);
        // Assert
        assert_eq!(mgr.get_plot("p1").unwrap().glyphs.len(), 1);
    }
    #[test]
    fn test_duplicate_glyph_aaa() {
        // Arrange
        let mut p = BokehPlot::new("p2", "Chart", "data.csv").unwrap();
        p.add_glyph(BokehGlyph::new("g1", GlyphType::Circle, "red"))
            .unwrap();
        // Act
        let result = p.add_glyph(BokehGlyph::new("g1", GlyphType::Bar, "blue"));
        // Assert
        assert!(matches!(result, Err(BokehError::DuplicateGlyph(_))));
    }
    #[test]
    fn test_plot_dimensions_aaa() {
        // Arrange
        let p = BokehPlot::new("p3", "Wide", "data.csv")
            .unwrap()
            .with_dimensions(1200, 600);
        // Act + Assert
        assert_eq!(p.width, 1200);
        assert_eq!(p.height, 600);
    }
    #[test]
    fn test_invalid_data_source_aaa() {
        // Arrange / Act
        let result = BokehPlot::new("p4", "Bad", "");
        // Assert
        assert!(matches!(result, Err(BokehError::InvalidDataSource(_))));
    }

    #[test]
    fn test_get_plot_not_found() {
        // Arrange
        let mgr = BokehManager::new();
        // Act / Assert
        assert!(matches!(
            mgr.get_plot("nonexistent"),
            Err(BokehError::PlotNotFound(_))
        ));
    }

    #[test]
    fn test_plot_default_dimensions() {
        // Arrange / Act
        let p = BokehPlot::new("p5", "Default", "data.csv").unwrap();
        // Assert
        assert_eq!(p.width, 800);
        assert_eq!(p.height, 400);
    }

    #[test]
    fn test_glyph_type_values() {
        // Arrange / Assert
        assert_eq!(GlyphType::Line, GlyphType::Line);
        assert_eq!(GlyphType::Circle, GlyphType::Circle);
        assert_eq!(GlyphType::Bar, GlyphType::Bar);
        assert_eq!(GlyphType::Patch, GlyphType::Patch);
        assert_eq!(GlyphType::Quad, GlyphType::Quad);
    }

    #[test]
    fn test_multiple_glyphs() {
        // Arrange
        let mut p = BokehPlot::new("p6", "Multi", "data.csv").unwrap();
        // Act
        p.add_glyph(BokehGlyph::new("g1", GlyphType::Line, "red"))
            .unwrap();
        p.add_glyph(BokehGlyph::new("g2", GlyphType::Circle, "blue"))
            .unwrap();
        p.add_glyph(BokehGlyph::new("g3", GlyphType::Bar, "green"))
            .unwrap();
        // Assert
        assert_eq!(p.glyphs.len(), 3);
    }

    #[test]
    fn test_manager_multiple_plots() {
        // Arrange
        let mut mgr = BokehManager::new();
        let p1 = BokehPlot::new("p1", "Plot 1", "d1.csv").unwrap();
        let p2 = BokehPlot::new("p2", "Plot 2", "d2.csv").unwrap();
        // Act
        mgr.add_plot(p1);
        mgr.add_plot(p2);
        // Assert
        assert!(mgr.get_plot("p1").is_ok());
        assert!(mgr.get_plot("p2").is_ok());
    }
}
