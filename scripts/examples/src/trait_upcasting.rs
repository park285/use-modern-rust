pub trait Named {
    fn name(&self) -> &str;
}

pub trait Service: Named {
    fn ready(&self) -> bool;
}

pub fn as_named(service: &dyn Service) -> &dyn Named {
    service
}
