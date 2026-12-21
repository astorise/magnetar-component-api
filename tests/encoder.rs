//! Smoke test that the `encoder-component-graph-producer` bindings compile
//! and expose `Guest::build_encoder_graph` and `export!` when enabled.

#[cfg(all(feature = "v1_12", feature = "encoder"))]
mod encoder_v1_12 {
    use magnetar_component_api::v1_12::encoder::{
        Guest, export, magnetar::model_component_graph::model_config::EncoderSettings,
    };

    struct Dummy;

    impl Guest for Dummy {
        fn build_encoder_graph(_sequence_length: u64) -> String {
            String::new()
        }
    }

    export!(Dummy);

    #[test]
    fn encoder_bindings_expose_encoder_settings_and_guest() {
        let _ = std::any::TypeId::of::<EncoderSettings>();
        let _: fn(u64) -> String = Dummy::build_encoder_graph;
    }
}
