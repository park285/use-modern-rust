use std::sync::Arc;

pub trait Named {
    fn name(&self) -> &str;
}

pub trait Service: Named {
    fn ready(&self) -> bool;
}

pub fn as_named(service: &dyn Service) -> &dyn Named {
    service
}

pub fn as_shared_named(service: Arc<dyn Service + Send + Sync>) -> Arc<dyn Named + Send + Sync> {
    service
}
