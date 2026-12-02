use crate::{
    Component, ComponentManager, Entity, EntityManager, Signature, System, SystemManager,
    component::{ComponentError, ComponentType},
    entity::EntityError,
    signature,
    system::SystemError,
};

#[derive(Default)]
pub struct EcsCore {
    // 或者叫 World
    component_manager: ComponentManager,
    entity_manager: EntityManager,
    system_manager: SystemManager,
}

impl EcsCore {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn create_entity(&mut self) -> Result<Entity, EcsError> {
        let entity = self.entity_manager.create_entity()?;
        Ok(entity)
    }
    pub fn destroy_entity(&mut self, entity: Entity) -> Result<(), EcsError> {
        self.entity_manager.destroy_entity(entity)?;
        self.component_manager.destroy_entity(entity);
        self.system_manager.destroy_entity(entity);
        Ok(())
    }

    pub fn register_component<T: Component>(&mut self) -> Result<ComponentType, EcsError> {
        Ok(self.component_manager.register_component::<T>()?)
    }

    pub fn add_component<T: Component>(
        &mut self,
        entity: Entity,
        component: T,
    ) -> Result<(), EcsError> {
        self.component_manager
            .add_component::<T>(entity, component)?;
        let mut signature = self.entity_manager.get_signature(entity)?;
        signature.set(self.component_manager.get_component_type::<T>()?, true);
        self.entity_manager.set_signature(entity, signature)?;
        self.system_manager
            .entity_signature_changed(entity, signature)?;
        Ok(())
    }

    pub fn remove_component<T: Component>(&mut self, entity: Entity) -> Result<(), EcsError> {
        self.component_manager.remove_component::<T>(entity)?;
        let mut signature = self.entity_manager.get_signature(entity)?;
        signature.set(self.component_manager.get_component_type::<T>()?, false);
        self.entity_manager.set_signature(entity, signature)?;
        self.system_manager
            .entity_signature_changed(entity, signature)?;
        Ok(())
    }

    pub fn get_component<T: Component>(&mut self, entity: Entity) -> Result<&T, EcsError> {
        Ok(self.component_manager.get_component::<T>(entity)?)
    }

    pub fn get_component_type<T: Component>(&mut self) -> Result<ComponentType, EcsError> {
        Ok(self.component_manager.get_component_type::<T>()?)
    }

    pub fn register_system<T: System>(
        &mut self,
        signature: Signature,
        system: T,
    ) -> Result<(), EcsError> {
        Ok(self
            .system_manager
            .register_system::<T>(system, signature)?)
    }

    pub fn update(&mut self,dt:f32)->Result<(),EcsError>{
        self.system_manager.update_all(dt, &mut self.component_manager);
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EcsError {
    Entity(EntityError),
    Component(ComponentError),
    System(SystemError),
}

impl From<EntityError> for EcsError {
    fn from(err: EntityError) -> Self {
        Self::Entity(err)
    }
}

impl From<ComponentError> for EcsError {
    fn from(err: ComponentError) -> Self {
        Self::Component(err)
    }
}

impl From<SystemError> for EcsError {
    fn from(err: SystemError) -> Self {
        Self::System(err)
    }
}
