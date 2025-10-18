use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};
use std::time::SystemTime;

// Discord RPC state
pub struct DiscordState {
    client: Option<DiscordIpcClient>,
    start_time: i64,
}

impl DiscordState {
    pub fn new() -> Self {
        Self {
            client: None,
            start_time: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64,
        }
    }

    pub fn connect(&mut self, client_id: &str) -> Result<(), Box<dyn std::error::Error>> {
        // Initialize Discord IPC
        let mut client = DiscordIpcClient::new(client_id);
        client.connect()?;
        
        self.client = Some(client);
        Ok(())
    }

    pub fn update_presence(&mut self, details: &str, state: &str) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(client) = &mut self.client {
            let payload = activity::Activity::new()
                .details(details)
                .state(state)
                .timestamps(activity::Timestamps::new()
                    .start(self.start_time))
                .assets(activity::Assets::new()
                    .large_image("game_icon") // Replace with your asset key
                    .large_text("Idle Blackhole"))
                .buttons(vec![
                    activity::Button::new("View Game", "https://ib.magmaservices.de"),
                ]);

            client.set_activity(payload)?;
        }
        
        Ok(())
    }

    pub fn clear_presence(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(client) = &mut self.client {
            client.clear_activity()?;
        }
        Ok(())
    }

    pub fn disconnect(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(mut client) = self.client.take() {
            client.close()?;
        }
        Ok(())
    }
}