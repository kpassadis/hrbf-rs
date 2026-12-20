use cmeans::Clusterer;
use cmeans::HyperParams;
use faer::Mat;

mod sampling;
mod utils;

pub struct Redout {
    w: Mat<f64>,
    b: Mat<f64>,
}

pub struct HeterogeneousForest<T: Clusterer> {
    learners: Vec<T>,
    redouts: Vec<Redout>,
}

impl<T: Clusterer> HeterogeneousForest<T> {

    pub(crate) fn fit_learners(&mut self, hyper_params: HyperParams, x: &Mat<f64>) {}

    pub fn transform(&self, x: &Mat<f64>) -> Mat<f64> {
        todo!()
    }
}

#[cfg(test)]
mod tests {}
