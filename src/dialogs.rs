pub async fn error_dialog(title: &str, description: String) {
    rfd::AsyncMessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_description(description)
        .set_buttons(rfd::MessageButtons::Ok)
        .set_title(title)
        .show()
        .await;
}
