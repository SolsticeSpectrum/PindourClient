pub mod packet;
pub mod render3d;
pub mod render2d;
pub mod world;

pub use packet::{PacketReceiveEvent, PacketSendEvent};
pub use render3d::Render3dEvent;
pub use render2d::Render2dEvent;
pub use world::TickEvent;

pub trait Cancellable {
    fn cancelled(&self) -> bool;
    fn set_cancelled(&mut self, cancelled: bool);

    fn cancel(&mut self) {
        self.set_cancelled(true);
    }
}
