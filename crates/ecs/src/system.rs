use std::{
    any::TypeId,
    collections::{HashMap, HashSet},
};

use crate::{ComponentManager, Entity, signature::Signature};

pub trait System: Send + Sync + 'static {
    fn name(&self) -> &str {
        std::any::type_name::<Self>()
    }
    fn update(&mut self, dt: f32, entities: &HashSet<Entity>, component_mgr: &mut ComponentManager);
}

pub struct SystemEntry {
    systems: Box<dyn System>,
    signature: Signature,
    entities: HashSet<Entity>,
}
#[derive(Default)]
pub struct SystemManager {
    system_entries: HashMap<TypeId, SystemEntry>,
}

impl SystemManager {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register_system<T: System>(
        &mut self,
        system: T,
        signature: Signature,
    ) -> Result<(), SystemError> {
        let type_id = TypeId::of::<T>();
        if self.system_entries.contains_key(&type_id) {
            return Err(SystemError::SystemAlreadyRegistered);
        }

        self.system_entries.insert(
            type_id,
            SystemEntry {
                systems: Box::new(system),
                signature,
                entities: HashSet::new(),
            },
        );

        Ok(())
    }

    pub fn destroy_entity(&mut self, entity: Entity) {
        for system_entry in self.system_entries.values_mut() {
            system_entry.entities.remove(&entity);
        }
    }

    pub fn entity_signature_changed(
        &mut self,
        entity: Entity,
        entity_signature: Signature,
    ) -> Result<(), SystemError> {
        for system_entry in self.system_entries.values_mut() {
            let system_signature = system_entry.signature;

            if (entity_signature & system_signature) == system_signature {
                system_entry.entities.insert(entity);
            } else {
                system_entry.entities.remove(&entity);
            }
        }
        Ok(())
    }
    pub fn update_all(&mut self, dt: f32, component_mgr: &mut ComponentManager) {
        for entry in self.system_entries.values_mut() {
            entry.systems.update(dt, &entry.entities, component_mgr);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SystemError {
    SystemAlreadyRegistered,
}
