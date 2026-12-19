pub struct Tray(pub async_channel::Sender<String>);
impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "focotron".into()
    }
    fn title(&self) -> String {
        "Focotrón".into()
    }
    fn icon_name(&self) -> String {
        "focotron".into()
    }
    fn activate(&mut self, _: i32, _: i32) {
        let _ = self.0.try_send("show".into());
    }
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        [
            ("Abrir Focotrón", "show"),
            ("Encender", "on"),
            ("Apagar", "off"),
            ("Modo noche", "240903"),
            ("Detectar", "scan"),
            ("Salir", "quit"),
        ]
        .into_iter()
        .map(|(label, key)| {
            ksni::menu::StandardItem {
                label: label.into(),
                activate: Box::new(move |t: &mut Self| {
                    let _ = t.0.try_send(key.into());
                }),
                ..Default::default()
            }
            .into()
        })
        .collect()
    }
}
