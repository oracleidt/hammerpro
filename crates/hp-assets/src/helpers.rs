mod env_beams;
mod fires;
mod fish;
pub(crate) mod lightglows;
pub(crate) mod overlays;
pub(crate) mod ropes;
pub(crate) mod spotlights;
mod suns;

use crate::producer::DerivedProducer;

pub(crate) fn producers() -> Vec<Box<dyn DerivedProducer>> {
    vec![
        Box::new(overlays::OverlayProducer::default()),
        Box::new(fish::FishProducer::default()),
        Box::new(ropes::RopeProducer::default()),
        Box::new(suns::SunProducer::default()),
        Box::new(spotlights::SpotlightProducer::default()),
        Box::new(env_beams::EnvBeamProducer::default()),
        Box::new(lightglows::LightGlowProducer::default()),
        Box::new(fires::FireGlowProducer::default()),
    ]
}
