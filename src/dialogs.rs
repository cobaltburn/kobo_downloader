pub async fn error_dialog(title: &str, description: String) {
    rfd::AsyncMessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_description(description)
        .set_buttons(rfd::MessageButtons::Ok)
        .set_title(title)
        .show()
        .await;
}

pub async fn select_save_file(title: String) -> Option<rfd::FileHandle> {
    rfd::AsyncFileDialog::new()
        .set_title("save epub")
        .set_file_name(format!("{title}.epub"))
        .add_filter("epub", &["epub"])
        .save_file()
        .await
}
