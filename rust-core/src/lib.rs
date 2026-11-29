use pyo3::prelude::*;

fn average(rows: &[(Option<f64>, Option<f64>)]) -> Option<f64> {
    let mut sum = 0.0;
    let mut count = 0;
    for &(score, maximum) in rows {
        if let (Some(s), Some(m)) = (score, maximum) {
            if m != 0.0 {
                sum += s / m * 10.0;
                count += 1;
            }
        }
    }
    if count == 0 { None } else { Some(sum / count as f64) }
}

#[pyfunction]
fn normalized_average(rows: Vec<(Option<f64>, Option<f64>)>) -> Option<f64> {
    average(&rows)
}

#[pymodule]
fn escolar_core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(normalized_average, m)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalized_scores() {
        assert_eq!(average(&[(Some(8.0),Some(10.0)),(Some(18.0),Some(20.0))]),Some(8.5));
    }
    #[test]
    fn excludes_missing_and_zero_maximum() {
        assert_eq!(average(&[(None,Some(10.0)),(Some(4.0),Some(0.0))]),None);
    }
    #[test]
    fn zero_score_is_valid() {
        assert_eq!(average(&[(Some(0.0),Some(10.0))]),Some(0.0));
    }
}
