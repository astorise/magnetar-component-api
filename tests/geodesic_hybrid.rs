//! The geodesic hybrid configuration is available through the guest bindings.

#[cfg(feature = "v1_18")]
#[test]
fn geodesic_hybrid_bindings_expose_order_geometry_and_gate() {
    use magnetar_component_api::v1_18::magnetar::model_component_graph::model_config::{
        DifferentialOutputGate, DifferentialTpaConfig, GateActivation, GeodesicHybridConfig,
        GeodesicHybridMixer, Mamba3MixerConfig, geodesic_hybrid,
    };

    let _query: fn() -> Option<GeodesicHybridConfig> = geodesic_hybrid;
    let config = GeodesicHybridConfig {
        layers: vec![
            GeodesicHybridMixer::Mamba3,
            GeodesicHybridMixer::DifferentialTpa,
        ],
        mamba3: Mamba3MixerConfig {
            heads: 48,
            head_dimension: 64,
            groups: 1,
            rank: 4,
            state_dimension: 128,
            angles: 32,
            epsilon: 1e-6,
            decay_floor: 1e-4,
            zero_centered_norm: true,
        },
        attention: DifferentialTpaConfig {
            query_heads: 48,
            signal_heads: 36,
            kv_heads: 12,
            head_dimension: 128,
            rank: 4,
            epsilon: 1e-6,
            zero_centered_norm: true,
            score_scale: 1.0 / 128.0,
            softcap: 150.0,
            window_left: 32_768,
            round_bfloat16: true,
        },
        attention_gate: Some(DifferentialOutputGate {
            activation: GateActivation::Silu,
            offset: 1.15,
        }),
        routed_input_size: 384,
        embedding_l2_epsilon: 1e-12,
        max_positions: 100_000,
    };
    assert_eq!(config.layers.len(), 2);
    assert_eq!(config.attention.query_heads, 48);
    assert_eq!(config.attention.window_left, 32_768);
    assert_eq!(config.mamba3.state_dimension, 128);
    assert_eq!(config.routed_input_size, 384);
    assert_eq!(config.attention_gate.unwrap().offset, 1.15);
}
