// SPDX-FileCopyrightText: Copyright (c) 2026 Contributors to the Eclipse Foundation
// SPDX-License-Identifier: Apache-2.0

//! Mock data helpers for OpenSOVD tests and examples.

use std::collections::HashMap;

use opensovd_core::{App, Area, Component, Fault, Topology};
use opensovd_models::{data::DataCategory, updates::UpdateStatus};
use opensovd_providers::{
    data::{Constant, DataProviderBuilder},
    faults::{BuiltFaultProvider, FaultProviderBuilder},
};
use serde_json::{Map, Value, json};

mod bulkdata;
mod updates;

pub use bulkdata::InMemoryBulkDataProvider;
mod log;
pub use log::InMemoryLogProvider;
pub use updates::{MockFeedback, MockUpdate, MockUpdateProvider};

#[expect(clippy::unwrap_used)]
fn mock_fault_provider() -> BuiltFaultProvider {
    FaultProviderBuilder::new()
        .fault(Fault {
            code: "fuelPressureLow".into(),
            scope: Some("powertrain".into()),
            display_code: None,
            fault_name: "Fuel rail pressure below limit".into(),
            fault_translation_id: Some("fault.fuel-pressure-low".into()),
            severity: Some(2),
            status: Some(Map::from_iter([(
                "aggregatedStatus".into(),
                Value::from("active"),
            )])),
            symptom: Some("Rail pressure stays below the commanded value".into()),
            symptom_translation_id: None,
            tags: vec!["powertrain".into()],
        })
        .environment_data(json!({ "engineTemperature": 93 }))
        .environment_data_schema(json!({
            "type": "object",
            "properties": { "engineTemperature": { "type": "integer" } },
            "required": ["engineTemperature"]
        }))
        .fault(Fault {
            code: "coolantSensorSignalLost".into(),
            scope: Some("powertrain".into()),
            display_code: None,
            fault_name: "No signal from coolant temperature sensor".into(),
            fault_translation_id: Some("fault.coolant-sensor-signal-lost".into()),
            severity: Some(4),
            status: Some(Map::from_iter([(
                "aggregatedStatus".into(),
                Value::from("passive"),
            )])),
            symptom: None,
            symptom_translation_id: None,
            tags: vec!["emissions".into()],
        })
        .build()
        .unwrap()
}

/// Creates a mock topology with sample ECU, gateway, and app entities.
///
/// # Panics
///
/// Panics if constant data values cannot be serialized (should not happen with valid literals).
#[must_use]
#[expect(clippy::too_many_lines, clippy::unwrap_used)]
pub async fn create_mock_topology() -> Topology {
    // ECU entity with sensor data and version info
    #[rustfmt::skip]
    let ecu_provider = DataProviderBuilder::new()
        .read_data(
            "voltage", "Battery Voltage",
            &DataCategory::CurrentData,
            Constant::new(12.6).unwrap(),
        )
            .groups(["power"])
            .tags(["sensor"])
        .read_data(
            "temperature", "Engine Temperature",
            &DataCategory::CurrentData,
            Constant::new(85.0).unwrap(),
        )
            .groups(["thermal"])
            .tags(["sensor"])
        .read_data(
            "sw.version", "Software Version",
            &DataCategory::IdentData,
            Constant::new("2.1.0").unwrap(),
        )
        .read_data(
            "sw.build_date", "Build Date",
            &DataCategory::IdentData,
            Constant::new("2025-12-15").unwrap(),
        )
        .read_data(
            "sw.sha1", "Git SHA1",
            &DataCategory::IdentData,
            Constant::new("b5d022b").unwrap(),
        )
        .read_data(
            "hw.version", "Hardware Version",
            &DataCategory::IdentData,
            Constant::new("1.0").unwrap(),
        )
        .read_data(
            "hw.revision", "Hardware Revision",
            &DataCategory::IdentData,
            Constant::new("A").unwrap(),
        )
        .read_data(
            "hw.sn", "Hardware Serial Number",
            &DataCategory::IdentData,
            Constant::new("ECU-HW-001-2025").unwrap(),
        )
        .build()
        .unwrap();

    let ecu = Component::new("ecu", "Engine Control Unit")
        .with_translation_id("ecu.name")
        .with_tags(vec!["powertrain".to_string(), "critical".to_string()])
        .with_metadata(HashMap::from([
            ("variant".to_string(), "v2".to_string()),
            ("manufacturer".to_string(), "ACME".to_string()),
        ]))
        .with_area_id("powertrain")
        .with_data_provider(ecu_provider)
        .with_fault_provider(mock_fault_provider());

    // Gateway entity with version data
    #[rustfmt::skip]
    let gateway_provider = DataProviderBuilder::new()
        .read_data(
            "sw.version", "Software Version",
            &DataCategory::IdentData,
            Constant::new("0.1.0-mock").unwrap(),
        )
        .read_data(
            "sw.build_date", "Build Date",
            &DataCategory::IdentData,
            Constant::new("2026-01-01").unwrap(),
        )
        .read_data(
            "sw.sha1", "Git SHA1",
            &DataCategory::IdentData,
            Constant::new("a4c011a").unwrap(),
        )
        .read_data(
            "hw.version", "Hardware Version",
            &DataCategory::IdentData,
            Constant::new("1.0").unwrap(),
        )
        .read_data(
            "hw.revision", "Hardware Revision",
            &DataCategory::IdentData,
            Constant::new("B").unwrap(),
        )
        .read_data(
            "hw.sn", "Hardware Serial Number",
            &DataCategory::IdentData,
            Constant::new("GW-HW-001-2025").unwrap(),
        )
        .read_data(
            "uptime", "System Uptime",
            &DataCategory::CurrentData,
            Constant::new(3600u64).unwrap(),
        )
        .build()
        .unwrap();

    let gateway = Component::new("gateway", "Vehicle Gateway")
        .with_tags(vec!["network".to_string()])
        .with_metadata(HashMap::from([(
            "firmware".to_string(),
            "1.2.3".to_string(),
        )]))
        .with_area_id("network")
        .with_data_provider(gateway_provider);

    // App 1: "engine_control" - Powertrain app with area membership
    #[rustfmt::skip]
    let engine_control_provider = DataProviderBuilder::new()
        .read_data(
            "app.version", "Application Version",
            &DataCategory::IdentData,
            Constant::new("3.2.1").unwrap(),
        )
        .read_data(
            "app.status", "Application Status",
            &DataCategory::CurrentData,
            Constant::new("running").unwrap(),
        )
        .read_data(
            "fuel_injection.rate", "Fuel Injection Rate",
            &DataCategory::CurrentData,
            Constant::new(2.5).unwrap(),
        )
            .tags(["sensor"])
        .build()
        .unwrap();

    let engine_control = App::new("engine_control", "Engine Control Application")
        .with_component_id("ecu")
        .with_translation_id("app.engine_control.name")
        .with_tags(vec!["powertrain".to_string(), "critical".to_string()])
        .with_metadata(HashMap::from([
            ("app_type".to_string(), "realtime".to_string()),
            ("priority".to_string(), "high".to_string()),
        ]))
        .with_area_id("powertrain")
        .with_data_provider(engine_control_provider)
        .with_fault_provider(mock_fault_provider());

    // App 2: "diagnostics" - Network app with minimal metadata
    #[rustfmt::skip]
    let diagnostics_provider = DataProviderBuilder::new()
        .read_data(
            "app.version", "Application Version",
            &DataCategory::IdentData,
            Constant::new("1.0.5").unwrap(),
        )
        .read_data(
            "active_connections", "Active Diagnostic Connections",
            &DataCategory::CurrentData,
            Constant::new(3u32).unwrap(),
        )
        .read_data(
            "messages_per_second", "Message Throughput",
            &DataCategory::CurrentData,
            Constant::new(150u32).unwrap(),
        )
        .build()
        .unwrap();

    let diagnostics = App::new("diagnostics", "Diagnostic Services")
        .with_component_id("gateway")
        .with_tags(vec!["network".to_string(), "service".to_string()])
        .with_area_id("network")
        .with_data_provider(diagnostics_provider);

    // App 3: "ota_manager" - No area membership (edge case)
    #[rustfmt::skip]
    let ota_provider = DataProviderBuilder::new()
        .read_data(
            "app.version", "Application Version",
            &DataCategory::IdentData,
            Constant::new("2.0.0").unwrap(),
        )
        .read_data(
            "update_available", "Update Available",
            &DataCategory::CurrentData,
            Constant::new(false).unwrap(),
        )
        .read_data(
            "last_check", "Last Update Check",
            &DataCategory::CurrentData,
            Constant::new("2026-01-28T10:00:00Z").unwrap(),
        )
        .build()
        .unwrap();

    let ota_manager = App::new("ota_manager", "OTA Update Manager")
        .with_component_id("gateway")
        .with_translation_id("app.ota.name")
        .with_tags(vec!["system".to_string(), "infrastructure".to_string()])
        .with_metadata(HashMap::from([(
            "update_channel".to_string(),
            "stable".to_string(),
        )]))
        .with_data_provider(ota_provider)
        .with_bulkdata_provider(
            InMemoryBulkDataProvider::default().with_permanent_entry("logs", "cannot_delete"),
        )
        .with_update_provider::<MockUpdate, MockFeedback, UpdateStatus>(MockUpdateProvider {
            failing: false,
        });
    // Note: NO with_area_id() - tests optional belongs-to

    // Areas
    let powertrain =
        Area::new("powertrain", "Powertrain Domain").with_tags(vec!["domain".to_string()]);

    let network = Area::new("network", "Network Domain").with_tags(vec!["domain".to_string()]);

    let topology = Topology::new();
    {
        let mut t = topology.write().await;
        t.add_component(ecu);
        t.add_component(gateway);
        t.add_app(engine_control);
        t.add_app(diagnostics);
        t.add_app(ota_manager);
        t.add_area(powertrain);
        t.add_area(network);
        // also add a second update provider to the server root that always fails
        t.add_update_provider::<MockUpdate, MockFeedback, UpdateStatus>(MockUpdateProvider {
            failing: true,
        });
    }
    topology
}

/// Creates a more realistic topology of a car: transmission, brakes, tyres, body,
/// climate, airbag, instrument cluster and ADAS ECUs with sensor data and apps
///
/// # Panics
///
/// Panics if constant data values cannot be serialized (should not happen with valid literals).
#[must_use]
#[expect(clippy::too_many_lines, clippy::type_complexity, clippy::unwrap_used)]
pub async fn create_car_topology() -> Topology {
    // (component id, name, area, [(data id, name, value)])
    #[rustfmt::skip]
    let ecus: &[(&str, &str, &str, &[(&str, &str, f64)])] = &[
        ("tcu", "Transmission Control Unit", "powertrain", &[
            ("gear", "Selected Gear", 4.0), ("oil_temperature", "Oil Temperature [°C]", 92.0),
            ("input_shaft_speed", "Input Shaft Speed [rpm]", 2150.0),
            ("output_shaft_speed", "Output Shaft Speed [rpm]", 1980.0)]),
        ("abs", "ABS / ESC Controller", "chassis", &[
            ("wheel_speed_fl", "Wheel Speed Front Left [km/h]", 52.1),
            ("wheel_speed_fr", "Wheel Speed Front Right [km/h]", 52.3),
            ("wheel_speed_rl", "Wheel Speed Rear Left [km/h]", 51.9),
            ("wheel_speed_rr", "Wheel Speed Rear Right [km/h]", 52.0),
            ("brake_pressure", "Brake Pressure [bar]", 0.0), ("yaw_rate", "Yaw Rate [°/s]", 0.4),
            ("steering_angle", "Steering Angle [°]", -2.5)]),
        ("tpms", "Tyre Pressure Monitoring", "chassis", &[
            ("tire_pressure_fl", "Tyre Pressure Front Left [bar]", 2.4),
            ("tire_pressure_fr", "Tyre Pressure Front Right [bar]", 2.4),
            ("tire_pressure_rl", "Tyre Pressure Rear Left [bar]", 2.3),
            ("tire_pressure_rr", "Tyre Pressure Rear Right [bar]", 2.4),
            ("tire_temperature", "Tyre Temperature [°C]", 31.0)]),
        ("bcm", "Body Control Module", "body", &[
            ("doors_open", "Open Doors", 0.0), ("central_lock", "Central Lock (1 = locked)", 1.0),
            ("headlight_state", "Headlight State", 1.0), ("wiper_speed", "Wiper Speed", 0.0),
            ("ambient_temperature", "Ambient Temperature [°C]", 7.5)]),
        ("hvac", "Climate Control", "body", &[
            ("cabin_temperature", "Cabin Temperature [°C]", 21.5),
            ("target_temperature", "Target Temperature [°C]", 22.0), ("fan_speed", "Fan Speed", 2.0),
            ("compressor_load", "A/C Compressor Load [%]", 35.0),
            ("refrigerant_pressure", "Refrigerant Pressure [bar]", 11.5)]),
        ("airbag", "Airbag Control Unit", "body", &[
            ("crash_event_count", "Stored Crash Events", 0.0),
            ("driver_belt_buckled", "Driver Belt Buckled", 1.0),
            ("passenger_occupied", "Passenger Seat Occupied", 0.0)]),
        ("cluster", "Instrument Cluster", "body", &[
            ("vehicle_speed", "Vehicle Speed [km/h]", 52.0), ("engine_rpm", "Engine Speed [rpm]", 2150.0),
            ("fuel_level", "Fuel Level [%]", 63.5), ("odometer", "Odometer [km]", 48213.4)]),
        ("adas", "ADAS Camera and Radar", "adas", &[
            ("lane_offset", "Lane Offset [m]", 0.12),
            ("front_object_distance", "Front Object Distance [m]", 45.0),
            ("front_object_speed", "Front Object Speed [km/h]", 48.0),
            ("acc_set_speed", "ACC Set Speed [km/h]", 100.0)]),
    ];

    let topology = create_mock_topology().await;
    {
        let mut t = topology.write().await;
        for &(id, name, area, sensors) in ecus {
            let mut data = DataProviderBuilder::new()
                .read_data(
                    "sw.version",
                    "Software Version",
                    &DataCategory::IdentData,
                    Constant::new("1.0.0").unwrap(),
                )
                .read_data(
                    "hw.sn",
                    "Hardware Serial Number",
                    &DataCategory::IdentData,
                    Constant::new(format!("{}-HW-001", id.to_uppercase())).unwrap(),
                );
            for &(data_id, data_name, value) in sensors {
                data = data
                    .read_data(
                        data_id,
                        data_name,
                        &DataCategory::CurrentData,
                        Constant::new(value).unwrap(),
                    )
                    .tags(["sensor"]);
            }
            t.add_component(
                Component::new(id, name)
                    .with_area_id(area)
                    .with_data_provider(data.build().unwrap()),
            );
        }
        for (id, name) in [
            ("chassis", "Chassis Domain"),
            ("body", "Body Domain"),
            ("adas", "ADAS Domain"),
        ] {
            t.add_area(Area::new(id, name).with_tags(vec!["domain".to_string()]));
        }
        for (id, name, host, area) in [
            ("traction_control", "Traction Control", "abs", "chassis"),
            (
                "climate_control",
                "Climate Control Application",
                "hvac",
                "body",
            ),
            ("lane_keeping", "Lane Keeping Assist", "adas", "adas"),
        ] {
            let data = DataProviderBuilder::new()
                .read_data(
                    "app.version",
                    "Application Version",
                    &DataCategory::IdentData,
                    Constant::new("1.0.0").unwrap(),
                )
                .read_data(
                    "app.status",
                    "Application Status",
                    &DataCategory::CurrentData,
                    Constant::new("running").unwrap(),
                )
                .build()
                .unwrap();
            t.add_app(
                App::new(id, name)
                    .with_component_id(host)
                    .with_area_id(area)
                    .with_data_provider(data),
            );
        }
    }
    topology
}
