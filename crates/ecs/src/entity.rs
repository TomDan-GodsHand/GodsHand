use std::collections::VecDeque;

use crate::signature::Signature;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity {
    index: usize,
}

pub const INITIAL_ENTITIES_COUNT: usize = 1024;
pub const MAX_ENTITIES_COUNT: usize = 10 * INITIAL_ENTITIES_COUNT;

pub struct EntityManager {
    available_entities: VecDeque<Entity>,
    signatures: Vec<Signature>,
    alive_count: usize,
}
impl Default for EntityManager {
    fn default() -> Self {
        Self::new()
    }
}

impl EntityManager {
    pub fn new() -> Self {
        let available_entities = (0..INITIAL_ENTITIES_COUNT as usize)
            .map(|index| Entity { index })
            .collect::<VecDeque<_>>();

        Self {
            available_entities,
            signatures: vec![Signature::default(); INITIAL_ENTITIES_COUNT],
            alive_count: 0,
        }
    }

    pub fn create_entity(&mut self) -> Result<Entity, EntityError> {
        if self.alive_count >= MAX_ENTITIES_COUNT {
            return Err(EntityError::MaxEntitiesReached);
        }
        if self.available_entities.is_empty() {
            self.grow_entities()?; // 失败会自动提前 return Err(...)，成功则继续往下走
        }
        let entity = self
            .available_entities
            .pop_front()
            .ok_or(EntityError::MaxEntitiesReached)?;

        self.alive_count += 1;
        Ok(entity)
    }

    pub fn destroy_entity(&mut self, entity: Entity) -> Result<(), EntityError> {
        if entity.index > MAX_ENTITIES_COUNT {
            return Err(EntityError::MaxEntitiesReached);
        }

        self.signatures[entity.index] = Signature::default();
        self.available_entities.push_back(entity);
        self.alive_count -= 1;
        Ok(())
    }
    pub fn set_signature(
        &mut self,
        entity: Entity,
        signature: Signature,
    ) -> Result<(), EntityError> {
        if entity.index > MAX_ENTITIES_COUNT {
            return Err(EntityError::MaxEntitiesReached);
        }
        self.signatures[entity.index] = signature;

        Ok(())
    }

    pub fn get_signature(&mut self, entity: Entity) -> Result<Signature, EntityError> {
        if entity.index > MAX_ENTITIES_COUNT {
            return Err(EntityError::MaxEntitiesReached);
        }
        let sign = self.signatures[entity.index];
        Ok(sign)
    }

    fn grow_entities(&mut self) -> Result<(), EntityError> {
        let current_cap = self.signatures.len();
        if current_cap >= MAX_ENTITIES_COUNT {
            return Err(EntityError::MaxEntitiesReached);
        }

        let remaining = MAX_ENTITIES_COUNT - current_cap;
        let grow_count = INITIAL_ENTITIES_COUNT.min(remaining);
        let new_cap = current_cap + grow_count;

        self.signatures.resize(new_cap, Signature::default());
        for index in current_cap..new_cap {
            self.available_entities.push_back(Entity { index });
        }

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntityError {
    MaxEntitiesReached,    // 达到最大数量上限
    InvalidEntity(Entity), // 顺便留给后面 destroy / get_signature 校验过期实体用
}
