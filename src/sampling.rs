pub enum FeatureSampling {
    Uniform {
        n_features: usize,
    },
    Stratified {
        features_per_block: Vec<usize>,
    },
    Bernoulli {
        probabilities: Vec<f64>,
    },
    BlockDropout {
        block_probabilities: Vec<f64>,
    },
    Hierarchical {
        block_probabilities: Vec<f64>,
        features_per_block: Vec<usize>,
    },
}

pub enum ObservationSampling {
    Full,
    Bootstrap { sample_size: usize },
    Subsample { sample_size: usize },
}
