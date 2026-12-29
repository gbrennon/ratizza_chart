const TOTAL_EPSILON: f64 = 1e-9;

#[derive(Clone, Debug, PartialEq)]
pub struct Slice {
    pub label: String,
    pub percentage: f64,
}

impl Slice {
    pub fn new(label: impl Into<String>, percentage: f64) -> Self {
        Self {
            label: label.into(),
            percentage,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum AddSliceError {
    EmptyLabel,
    NonPositive,
    ExceedsTotal,
}

#[derive(Debug, PartialEq)]
pub enum PercentageError {
    Invalid,
    NonPositive,
    OverOneHundred,
}

pub fn parse_percentage(input: &str) -> Result<f64, PercentageError> {
    let percentage = input
        .trim()
        .parse::<f64>()
        .map_err(|_| PercentageError::Invalid)?;
    if !percentage.is_finite() {
        return Err(PercentageError::Invalid);
    }
    if percentage <= 0.0 {
        return Err(PercentageError::NonPositive);
    }
    if percentage > 100.0 {
        return Err(PercentageError::OverOneHundred);
    }
    Ok(percentage)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputField {
    Label,
    Percentage,
}

pub struct App {
    pub slices: Vec<Slice>,
    pub label_input: String,
    pub percentage_input: String,
    pub focused_field: InputField,
    pub selected: usize,
    pub status: String,
    pub should_quit: bool,
    editing: Option<usize>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            slices: Vec::new(),
            label_input: String::new(),
            percentage_input: String::new(),
            focused_field: InputField::Label,
            selected: 0,
            status: String::new(),
            should_quit: false,
            editing: None,
        }
    }
}

impl App {
    pub fn with_slices(slices: Vec<Slice>) -> Self {
        Self {
            slices,
            ..Self::default()
        }
    }
    pub fn total_percentage(&self) -> f64 {
        self.slices.iter().map(|slice| slice.percentage).sum()
    }
    pub fn unfilled_percentage(&self) -> f64 {
        (100.0 - self.total_percentage()).max(0.0)
    }

    pub fn add_slice(&mut self, label: &str, percentage: f64) -> Result<(), AddSliceError> {
        let label = label.trim();
        if label.is_empty() {
            return Err(AddSliceError::EmptyLabel);
        }
        if !percentage.is_finite() || percentage <= 0.0 {
            return Err(AddSliceError::NonPositive);
        }
        if self.total_percentage() + percentage > 100.0 + TOTAL_EPSILON {
            return Err(AddSliceError::ExceedsTotal);
        }
        self.slices.push(Slice::new(label, percentage));
        self.selected = self.slices.len() - 1;
        Ok(())
    }

    pub fn add_from_inputs(&mut self) {
        let percentage = match parse_percentage(&self.percentage_input) {
            Ok(value) => value,
            Err(error) => {
                self.status = format!("Percentage error: {error:?}");
                return;
            }
        };
        if let Some(index) = self.editing {
            let label = self.label_input.trim();
            if label.is_empty() {
                self.status = "Label cannot be empty".into();
                return;
            }
            let other_total = self.total_percentage() - self.slices[index].percentage;
            if other_total + percentage > 100.0 + TOTAL_EPSILON {
                self.status = "Total cannot exceed 100%".into();
                return;
            }
            self.slices[index] = Slice::new(label, percentage);
            self.selected = index;
            self.editing = None;
            self.status = "Slice updated".into();
        } else {
            match self.add_slice(&self.label_input.clone(), percentage) {
                Ok(()) => self.status = "Slice added".into(),
                Err(error) => {
                    self.status = format!("Cannot add slice: {error:?}");
                    return;
                }
            }
        }
        self.label_input.clear();
        self.percentage_input.clear();
    }

    pub fn begin_edit(&mut self) {
        if let Some(slice) = self.slices.get(self.selected) {
            self.label_input = slice.label.clone();
            self.percentage_input = format_number(slice.percentage);
            self.editing = Some(self.selected);
            self.focused_field = InputField::Label;
            self.status = "Editing selected slice".into();
        }
    }

    pub fn delete_selected(&mut self) {
        if self.slices.is_empty() {
            return;
        }
        self.slices.remove(self.selected);
        self.selected = self.selected.min(self.slices.len().saturating_sub(1));
        self.status = "Slice deleted".into();
    }

    pub fn move_selection(&mut self, delta: isize) {
        if self.slices.is_empty() {
            return;
        }
        let next = self.selected as isize + delta;
        self.selected = next.clamp(0, self.slices.len() as isize - 1) as usize;
    }

    pub fn cycle_focus(&mut self) {
        self.focused_field = match self.focused_field {
            InputField::Label => InputField::Percentage,
            InputField::Percentage => InputField::Label,
        };
    }
}

fn format_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value:.2}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remaining_percentage_is_visible_until_full() {
        let app = App::with_slices(vec![Slice::new("Cheese", 25.0)]);
        assert_eq!(app.total_percentage(), 25.0);
        assert_eq!(app.unfilled_percentage(), 75.0);
    }

    #[test]
    fn percentage_over_total_is_rejected() {
        let mut app = App::default();
        app.add_slice("Cheese", 60.0).unwrap();
        assert_eq!(
            app.add_slice("Sauce", 40.01),
            Err(AddSliceError::ExceedsTotal)
        );
    }

    #[test]
    fn percentage_input_rejects_invalid_and_non_positive_values() {
        assert_eq!(parse_percentage("abc"), Err(PercentageError::Invalid));
        assert_eq!(parse_percentage("0"), Err(PercentageError::NonPositive));
        assert_eq!(parse_percentage("12.5").unwrap(), 12.5);
    }

    #[test]
    fn add_from_inputs_clears_inputs_and_selects_new_slice() {
        let mut app = App::default();
        app.label_input = "Cheese".into();
        app.percentage_input = "25".into();
        app.add_from_inputs();
        assert_eq!(app.slices, vec![Slice::new("Cheese", 25.0)]);
        assert!(app.label_input.is_empty());
        assert!(app.percentage_input.is_empty());
        assert_eq!(app.selected, 0);
    }

    #[test]
    fn deleting_selected_slice_restores_unfilled_percentage() {
        let mut app = App::with_slices(vec![Slice::new("Cheese", 25.0), Slice::new("Sauce", 25.0)]);
        app.selected = 1;
        app.delete_selected();
        assert_eq!(app.unfilled_percentage(), 75.0);
        assert_eq!(app.slices[0].label, "Cheese");
    }
}
