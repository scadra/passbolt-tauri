// src-tauri/src/services/background_topic_service.rs
// One arm = one topic Rust handles natively. For pure forwarding,
// fall through to the catch-all `handlers::buffer_or_forward_to_rendered`.

match ipc.topic.as_str() {
    t if t == AuthenticationTopics::AFTER_LOGIN => bg::handle_after_login(app, state, &ipc),
    t if t == AuthenticationTopics::LOG_OUT     => bg::handle_logout(app, state),

    // Forward-only topics — no Rust logic, just relay to Rendered.
    t if t == ProgressTopics::PROGRESSOPENDIALOG
        || t == ProgressTopics::PROGRESSCLOSEDIALOG => {
        handlers::buffer_or_forward_to_rendered(app, state, ipc);
    }

    unknown_topic => {
        if !super::rendered_topic_service::is_valid_uuid(unknown_topic) {
            warn!("[BackgroundTopic] Unknown non-UUID topic, dropping: {}", unknown_topic);
            return;
        }
        bg::handle_response_forward(app, state, ipc) // requestId-as-topic reply
    }
}
