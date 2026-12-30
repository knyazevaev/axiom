//! Вопросы помощника к ИИ отключены: данные вкладок и вопросы не отправляются
//! внешнему посреднику. Ответ интерфейсу — «выключено».

use super::App;
use crate::ipc::ToUi;

impl App {
    pub(super) fn agent_ask(&mut self, id: u32, _body: String) {
        self.send(&ToUi::AgentReply {
            id,
            reply: None,
            error: Some("off"),
        });
    }

    pub(super) fn on_agent(&self, _reply: crate::agent::Reply) {
        // Сетевой помощник отключён; оставлено для совместимости событий.
    }
}
