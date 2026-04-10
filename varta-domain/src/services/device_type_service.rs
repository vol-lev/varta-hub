use super::context::ServiceContext;
use crate::error::{DomainError, DomainResult};
use crate::models::device_type::{CreateDeviceType, DeviceType, DeviceTypeId, UpdateDeviceType};

pub(super) fn list(ctx: &ServiceContext) -> Vec<DeviceType> {
    ctx.state.device_types.values().cloned().collect()
}

pub(super) fn get(ctx: &ServiceContext, id: DeviceTypeId) -> DomainResult<DeviceType> {
    ctx.state
        .device_types
        .get(&id)
        .cloned()
        .ok_or_else(|| DomainError::NotFound {
            entity: "DeviceType",
            id: id.into_inner().to_string(),
        })
}

pub(super) async fn register(
    ctx: &mut ServiceContext,
    input: CreateDeviceType,
) -> DomainResult<DeviceType> {
    let name_str = input.name.clone().into_inner();
    let exists = ctx
        .state
        .device_types
        .values()
        .any(|dt| dt.name().clone().into_inner() == name_str);
    if exists {
        return Err(DomainError::Duplicate {
            entity: "DeviceType",
            id: name_str,
        });
    }
    let dt = ctx.device_type_repo.create(&input).await?;
    ctx.state.device_types.insert(dt.id(), dt.clone());
    Ok(dt)
}

pub(super) async fn update(
    ctx: &mut ServiceContext,
    input: UpdateDeviceType,
) -> DomainResult<DeviceType> {
    let id = input.id;
    let updated = ctx.device_type_repo.update(&input).await?;
    ctx.state.device_types.insert(id, updated.clone());
    Ok(updated)
}

pub(super) async fn delete(ctx: &mut ServiceContext, id: DeviceTypeId) -> DomainResult<()> {
    let rows = ctx.device_type_repo.delete(id).await?;
    if rows == 0 {
        return Err(DomainError::NotFound {
            entity: "DeviceType",
            id: id.into_inner().to_string(),
        });
    }
    ctx.state.device_types.remove(&id);
    Ok(())
}
