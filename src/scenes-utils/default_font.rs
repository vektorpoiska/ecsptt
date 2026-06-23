
// external
use bevy::prelude::*;



const DEFAULT_FONT_PATH: &'static str = "fonts/JetBrainsMono-Regular.ttf";


#[derive(Resource)]
pub struct AppDefaultFont {
    pub font_handle: Handle<Font>,
}

pub struct DefaultFontLocalPlugin;

impl Plugin for DefaultFontLocalPlugin {

    fn build(&self, app: &mut App) {

        app.init_asset::<Font>();
        app.add_systems(PreStartup, setup_default_font);
    }
}

fn setup_default_font(mut cmd: Commands, asset_server: Res<AssetServer>) {

    let font_handle: Handle<Font> = asset_server.load(DEFAULT_FONT_PATH);
    assert!(font_handle.is_strong());
    cmd.insert_resource(AppDefaultFont{font_handle});
}
