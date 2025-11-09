//! Statistical utility functions for analyzing benchmark data

/// Statistical functions for metric analysis
pub struct Statistics;

impl Statistics {
    /// Calculate the mean (average) of a dataset
    pub fn mean(data: &[f64]) -> f64 {
        if data.is_empty() {
            return 0.0;
        }
        data.iter().sum::<f64>() / data.len() as f64
    }

    /// Calculate the standard deviation of a dataset
    pub fn std_dev(data: &[f64]) -> f64 {
        if data.len() < 2 {
            return 0.0;
        }

        let mean = Self::mean(data);
        let variance = data
            .iter()
            .map(|value| {
                let diff = value - mean;
                diff * diff
            })
            .sum::<f64>()
            / (data.len() - 1) as f64;

        variance.sqrt()
    }

    /// Calculate the variance of a dataset
    pub fn variance(data: &[f64]) -> f64 {
        if data.len() < 2 {
            return 0.0;
        }

        let mean = Self::mean(data);
        data.iter()
            .map(|value| {
                let diff = value - mean;
                diff * diff
            })
            .sum::<f64>()
            / (data.len() - 1) as f64
    }

    /// Calculate a specific percentile of a sorted or unsorted dataset
    /// percentile should be between 0.0 and 100.0
    pub fn percentile(data: &[f64], percentile: f64) -> f64 {
        if data.is_empty() {
            return 0.0;
        }

        let mut sorted = data.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        let index = (percentile / 100.0) * (sorted.len() - 1) as f64;
        let lower = index.floor() as usize;
        let upper = index.ceil() as usize;

        if lower == upper {
            sorted[lower]
        } else {
            let weight = index - lower as f64;
            sorted[lower] * (1.0 - weight) + sorted[upper] * weight
        }
    }

    /// Calculate the median (50th percentile) of a dataset
    pub fn median(data: &[f64]) -> f64 {
        Self::percentile(data, 50.0)
    }

    /// Calculate the minimum value in a dataset
    pub fn min(data: &[f64]) -> f64 {
        data.iter().cloned().fold(f64::INFINITY, |a, b| a.min(b))
    }

    /// Calculate the maximum value in a dataset
    pub fn max(data: &[f64]) -> f64 {
        data.iter()
            .cloned()
            .fold(f64::NEG_INFINITY, |a, b| a.max(b))
    }

    /// Calculate the range (max - min) of a dataset
    pub fn range(data: &[f64]) -> f64 {
        if data.is_empty() {
            return 0.0;
        }
        Self::max(data) - Self::min(data)
    }

    /// Calculate the coefficient of variation (CV) - ratio of std dev to mean
    pub fn coefficient_of_variation(data: &[f64]) -> f64 {
        let mean = Self::mean(data);
        if mean == 0.0 {
            return 0.0;
        }
        (Self::std_dev(data) / mean) * 100.0
    }

    /// Calculate the interquartile range (IQR) - Q3 - Q1
    pub fn iqr(data: &[f64]) -> f64 {
        let q1 = Self::percentile(data, 25.0);
        let q3 = Self::percentile(data, 75.0);
        q3 - q1
    }

    /// Calculate the sum of a dataset
    pub fn sum(data: &[f64]) -> f64 {
        data.iter().sum()
    }

    /// Calculate z-score for a value in a dataset
    pub fn z_score(value: f64, data: &[f64]) -> f64 {
        let mean = Self::mean(data);
        let std_dev = Self::std_dev(data);
        if std_dev == 0.0 {
            return 0.0;
        }
        (value - mean) / std_dev
    }

    /// Check if a value is an outlier using the IQR method
    /// Returns true if the value is more than 1.5 * IQR away from Q1 or Q3
    pub fn is_outlier(value: f64, data: &[f64]) -> bool {
        let q1 = Self::percentile(data, 25.0);
        let q3 = Self::percentile(data, 75.0);
        let iqr = q3 - q1;
        let lower_bound = q1 - 1.5 * iqr;
        let upper_bound = q3 + 1.5 * iqr;
        value < lower_bound || value > upper_bound
    }

    /// Calculate the geometric mean of a dataset
    pub fn geometric_mean(data: &[f64]) -> f64 {
        if data.is_empty() {
            return 0.0;
        }
        let product: f64 = data.iter().product();
        product.powf(1.0 / data.len() as f64)
    }

    /// Calculate the harmonic mean of a dataset
    pub fn harmonic_mean(data: &[f64]) -> f64 {
        if data.is_empty() {
            return 0.0;
        }
        let sum_reciprocals: f64 = data.iter().map(|x| 1.0 / x).sum();
        data.len() as f64 / sum_reciprocals
    }

    /// Calculate skewness of a dataset (measure of asymmetry)
    pub fn skewness(data: &[f64]) -> f64 {
        if data.len() < 3 {
            return 0.0;
        }

        let mean = Self::mean(data);
        let std_dev = Self::std_dev(data);

        if std_dev == 0.0 {
            return 0.0;
        }

        let n = data.len() as f64;
        let sum_cubed_deviations: f64 = data
            .iter()
            .map(|x| {
                let z = (x - mean) / std_dev;
                z * z * z
            })
            .sum();

        (n / ((n - 1.0) * (n - 2.0))) * sum_cubed_deviations
    }

    /// Calculate kurtosis of a dataset (measure of tailedness)
    pub fn kurtosis(data: &[f64]) -> f64 {
        if data.len() < 4 {
            return 0.0;
        }

        let mean = Self::mean(data);
        let std_dev = Self::std_dev(data);

        if std_dev == 0.0 {
            return 0.0;
        }

        let n = data.len() as f64;
        let sum_fourth_deviations: f64 = data
            .iter()
            .map(|x| {
                let z = (x - mean) / std_dev;
                z * z * z * z
            })
            .sum();

        let kurtosis =
            (n * (n + 1.0) / ((n - 1.0) * (n - 2.0) * (n - 3.0))) * sum_fourth_deviations;
        let correction = (3.0 * (n - 1.0) * (n - 1.0)) / ((n - 2.0) * (n - 3.0));

        kurtosis - correction
    }
}
