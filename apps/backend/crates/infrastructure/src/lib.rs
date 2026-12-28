//! Infraestructura compartida por API y worker: outbox durable (PostgreSQL) y utilidades de Redis.
//! PostgreSQL es la fuente de verdad; Redis es descartable y nunca decide dinero, stock ni jobs críticos.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod db;
pub mod heartbeat;
pub mod outbox;
pub mod redisx;
