/*! This example demonstrates how to interrupt on pin state change.

The LED will toggle every time the PB9 pin is shorted (without debouncing).
*/

#![no_std]
#![no_main]
use core::cell::RefCell;
use critical_section::{self, Mutex};
use gd32vf103xx_hal::{exti::{Exti, ExtiLine, TriggerEdge}, pac::Interrupt};
use panic_halt as _;
use longan_nano::hal::{pac, prelude::*, pac::*, eclic::*};
use longan_nano::led::{rgb, Led, RED};
use riscv_rt::entry;

static R_LED: Mutex<RefCell<Option<RED>>> = Mutex::new(RefCell::new(None));

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();
    let mut rcu = dp
        .RCU
        .configure()
        .ext_hf_clock(8.mhz())
        .sysclk(108.mhz())
        .freeze();

    let gpioa = dp.GPIOA.split(&mut rcu);
    let gpiob = dp.GPIOB.split(&mut rcu);
    let gpioc = dp.GPIOC.split(&mut rcu);

    let (mut red, mut green, mut blue) = rgb(gpioc.pc13, gpioa.pa1, gpioa.pa2);
    red.off();
    green.off();
    blue.off();

    critical_section::with(|cs|
        R_LED.borrow(cs).replace(Some(red))
    );

    // Make sure the pin is high when not shorted. A floating pin would keep flipping.
    let butb8 = gpiob.pb8.into_pull_up_input();

    // Configure external interrupts which feed into the interrupt controller
    let mut exti = Exti::new(dp.EXTI);
    let extiline = ExtiLine::from_gpio_line(butb8.pin_number()).unwrap();
    exti.listen(extiline, TriggerEdge::Falling);

    // Connect the pin to the external interrupt line
    let mut afio = dp.AFIO.constrain(&mut rcu);
    afio.extiss(gd32vf103xx_hal::gpio::Port::PBx, 8);

    // Configure the interrupt controller
    ECLIC::reset();
    ECLIC::set_threshold_level(Level::L0);
    ECLIC::set_level_priority_bits(LevelPriorityBits::L3P1);
    ECLIC::setup(
        Interrupt::EXTI_LINE9_5,
        gd32vf103xx_hal::eclic::TriggerType::FallingEdge,
        gd32vf103xx_hal::eclic::Level::L1,
        gd32vf103xx_hal::eclic::Priority::P1,
    );

    unsafe {
        ECLIC::unmask(Interrupt::EXTI_LINE9_5);
        riscv::interrupt::enable();
    };

    loop { }
}

/// The interrupt handler.
#[allow(non_snake_case)]
#[no_mangle]
fn EXTI_LINE9_5() {
    // This handler is responsible for EXTI interrupt lines 5 to 9, but this example uses only one line, so there's no need to check which one has been triggered.
    Exti::clear(ExtiLine::from_gpio_line(8).unwrap());

    critical_section::with(|cs| {
        if let Some(led) = R_LED.borrow(cs).borrow_mut().as_mut() {
            if led.is_on() {
                led.off();
            } else {
                led.on();
            }
        }
    })
}
