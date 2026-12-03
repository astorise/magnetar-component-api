//! The new history operations are available through the released guest bindings.

#[cfg(feature = "v1_17")]
#[test]
fn windowed_history_bindings_expose_both_operations() {
    use magnetar_component_api::v1_17::magnetar::model_component_graph::graph_builder::{
        TensorShape, windowed_kv_history_input, windowed_kv_history_output,
    };

    let _input: fn(&str, &TensorShape, u64) -> String = windowed_kv_history_input;
    let _output: fn(&str, &str) = windowed_kv_history_output;
}
