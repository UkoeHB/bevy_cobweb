//local shortcuts
use bevy_cobweb::prelude::*;
use crate::*;

//third-party shortcuts
use bevy::prelude::*;

//standard shortcuts


//-------------------------------------------------------------------------------------------------------------------

/// Observers are triggered by syscall.
#[test]
fn observer_syscall()
{
    let mut app = App::new();
    app.init_resource::<TestResource>()
        .add_observer(|_: On<Insert, TestComponentUnit>, mut test: ResMut<TestResource>| {
        test.0 += 1;
    });
    let world = app.world_mut();
    assert_eq!(world.resource::<TestResource>().0, 0);
    world.syscall((), |mut c: Commands| {
        c.spawn(TestComponentUnit);
    });
    assert_eq!(world.resource::<TestResource>().0, 1);
}

//-------------------------------------------------------------------------------------------------------------------
