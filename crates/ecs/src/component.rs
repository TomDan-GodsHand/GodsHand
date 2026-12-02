use std::{
    any::{Any, TypeId},
    collections::HashMap,
};

use crate::Entity;

pub const INITIAL_COMPONENTS_COUNT: usize = 32;
pub const MAX_COMPONENTS_COUNT: usize = 10 * INITIAL_COMPONENTS_COUNT;

pub type ComponentType = usize;

pub trait Component: Sized + Sync + Send + 'static {}

pub struct ComponentArray<T> {
    components: Vec<T>,
    entities: Vec<Entity>,
}

#[derive(Default)]
pub struct ComponentManager {
    component_types: HashMap<TypeId, ComponentType>,
    component_arrays: HashMap<TypeId, Box<dyn BaseComponentArray>>,
    next_component_type: ComponentType,
}

pub trait BaseComponentArray: Any + Send + Sync {
    fn entity_destroyed(&mut self, entity: Entity);
}

impl<T: Component> BaseComponentArray for ComponentArray<T> {
    fn entity_destroyed(&mut self, entity: Entity) {
        let _ = self.remove_data(entity);
    }
}

impl<T: Component> Default for ComponentArray<T> {
    fn default() -> Self {
        Self {
            components: Vec::new(),
            entities: Vec::new(),
        }
    }
}

impl<T: Component> ComponentArray<T> {
    pub fn insert_data(&mut self, entity: Entity, component: T) -> Result<(), ComponentError> {
        if self.entities.contains(&entity) {
            return Err(ComponentError::DuplicateComponent(entity));
        }

        self.entities.push(entity);
        self.components.push(component);
        Ok(())
    }

    pub fn remove_data(&mut self, entity: Entity) -> Result<(), ComponentError> {
        let idx = self
            .entities
            .iter()
            .position(|&e| e == entity)
            .ok_or(ComponentError::ComponentNotFound(entity))?;
        self.entities.swap_remove(idx);
        self.components.swap_remove(idx);
        Ok(())
    }

    pub fn get_data(&self, entity: Entity) -> Result<&T, ComponentError> {
        let idx = self
            .entities
            .iter()
            .position(|&e| e == entity)
            .ok_or(ComponentError::ComponentNotFound(entity))?;

        self.components
            .get(idx)
            .ok_or(ComponentError::ComponentNotFound(entity))
    }

    pub fn get_data_mut(&mut self, entity: Entity) -> Result<&mut T, ComponentError> {
        let idx = self
            .entities
            .iter()
            .position(|&e| e == entity)
            .ok_or(ComponentError::ComponentNotFound(entity))?;

        self.components
            .get_mut(idx)
            .ok_or(ComponentError::ComponentNotFound(entity))
    }
}

impl ComponentManager {
    fn get_component_array<T: Component>(&self) -> Result<&ComponentArray<T>, ComponentError> {
        let boxed = self
            .component_arrays
            .get(&TypeId::of::<T>())
            .ok_or(ComponentError::ComponentNotRegistered)?;

        let array = (boxed.as_ref() as &dyn Any)
            .downcast_ref::<ComponentArray<T>>()
            .ok_or(ComponentError::ComponentArrayTypeMismatch)?;

        Ok(array)
    }
    fn get_component_array_mut<T: Component>(
        &mut self,
    ) -> Result<&mut ComponentArray<T>, ComponentError> {
        let boxed = self
            .component_arrays
            .get_mut(&TypeId::of::<T>())
            .ok_or(ComponentError::ComponentNotRegistered)?;

        let array = (boxed.as_mut() as &mut dyn Any)
            .downcast_mut::<ComponentArray<T>>()
            .ok_or(ComponentError::ComponentArrayTypeMismatch)?;

        Ok(array)
    }

    pub fn register_component<T: Component>(&mut self) -> Result<ComponentType, ComponentError> {
        let type_id = TypeId::of::<T>();
        if self.component_types.contains_key(&type_id) {
            return Err(ComponentError::ComponentAlreadyRegistered);
        }
        let component_type = self.next_component_type;
        if component_type >= MAX_COMPONENTS_COUNT {
            return Err(ComponentError::MaxComponentsReached);
        }
        self.component_types
            .insert(type_id, self.next_component_type);
        self.component_arrays
            .insert(type_id, Box::new(ComponentArray::<T>::default()));
        self.next_component_type += 1;

        Ok(component_type)
    }

    pub fn get_component_type<T: Component>(&self) -> Result<ComponentType, ComponentError> {
        self.component_types
            .get(&TypeId::of::<T>())
            .copied()
            .ok_or(ComponentError::ComponentTypeNotFound)
    }

    pub fn add_component<T: Component>(
        &mut self,
        entity: Entity,
        component: T,
    ) -> Result<(), ComponentError> {
        self.get_component_array_mut()?
            .insert_data(entity, component)
    }

    pub fn remove_component<T: Component>(&mut self, entity: Entity) -> Result<(), ComponentError> {
        self.get_component_array_mut::<T>()?.remove_data(entity)
    }

    pub fn get_component<T: Component>(&self, entity: Entity) -> Result<&T, ComponentError> {
        self.get_component_array()?.get_data(entity)
    }

    pub fn get_component_mut<T: Component>(&mut self, entity: Entity) -> Result<&mut T, ComponentError> {
        self.get_component_array_mut()?.get_data_mut(entity)
    }
    pub fn destroy_entity(&mut self, entity: Entity) {
        for component in self.component_arrays.values_mut() {
            component.entity_destroyed(entity);
        }
    }
    pub fn new() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComponentError {
    DuplicateComponent(Entity),
    ComponentNotFound(Entity),
    ComponentNotRegistered,
    ComponentArrayTypeMismatch,
    ComponentTypeNotFound,
    ComponentAlreadyRegistered,
    MaxComponentsReached,
}
