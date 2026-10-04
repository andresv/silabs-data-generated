// Per-chip PAC content: peripheral module decls, typed peripheral
// consts, interrupt enum + cortex-m-rt glue, memory map.
// Generated for EFM32GG995F1024.
//
// `lib.rs` includes this file at the crate root, through the
// `SILABS_METAPAC_PAC_PATH` env var from `build.rs`. `#[path]`
// resolves relative to this file, so `../../peripherals/...`
// reaches the shared chiptool modules in `src/peripherals/`.

// Chiptool peripheral modules (shared register/field types).
#[path = "../../peripherals/acmp_s0v1.rs"]
pub mod acmp_s0v1;
#[path = "../../peripherals/adc_s0v1.rs"]
pub mod adc_s0v1;
#[path = "../../peripherals/aes_s0v1.rs"]
pub mod aes_s0v1;
#[path = "../../peripherals/burtc_s0v1.rs"]
pub mod burtc_s0v1;
#[path = "../../peripherals/cmu_s0v1.rs"]
pub mod cmu_s0v1;
#[path = "../../peripherals/dac_s0v1.rs"]
pub mod dac_s0v1;
#[path = "../../peripherals/devinfo_s0v1.rs"]
pub mod devinfo_s0v1;
#[path = "../../peripherals/dma_s0v1.rs"]
pub mod dma_s0v1;
#[path = "../../peripherals/ebi_s0v1.rs"]
pub mod ebi_s0v1;
#[path = "../../peripherals/emu_s0v1.rs"]
pub mod emu_s0v1;
#[path = "../../peripherals/etm_s0v1.rs"]
pub mod etm_s0v1;
#[path = "../../peripherals/gpio_s0v1.rs"]
pub mod gpio_s0v1;
#[path = "../../peripherals/i2c_s0v1.rs"]
pub mod i2c_s0v1;
#[path = "../../peripherals/lcd_s0v1.rs"]
pub mod lcd_s0v1;
#[path = "../../peripherals/lesense_s0v1.rs"]
pub mod lesense_s0v1;
#[path = "../../peripherals/letimer_s0v1.rs"]
pub mod letimer_s0v1;
#[path = "../../peripherals/leuart_s0v1.rs"]
pub mod leuart_s0v1;
#[path = "../../peripherals/msc_s0v1.rs"]
pub mod msc_s0v1;
#[path = "../../peripherals/pcnt_s0v1.rs"]
pub mod pcnt_s0v1;
#[path = "../../peripherals/prs_s0v1.rs"]
pub mod prs_s0v1;
#[path = "../../peripherals/rmu_s0v1.rs"]
pub mod rmu_s0v1;
#[path = "../../peripherals/romtable_s0v1.rs"]
pub mod romtable_s0v1;
#[path = "../../peripherals/rtc_s0v1.rs"]
pub mod rtc_s0v1;
#[path = "../../peripherals/timer_s0v1.rs"]
pub mod timer_s0v1;
#[path = "../../peripherals/usart_s0v1.rs"]
pub mod usart_s0v1;
#[path = "../../peripherals/usb_s0v1.rs"]
pub mod usb_s0v1;
#[path = "../../peripherals/vcmp_s0v1.rs"]
pub mod vcmp_s0v1;
#[path = "../../peripherals/wdog_s0v1.rs"]
pub mod wdog_s0v1;

// Version-neutral aliases for single-version kinds.
pub use acmp_s0v1 as acmp;
pub use adc_s0v1 as adc;
pub use aes_s0v1 as aes;
pub use burtc_s0v1 as burtc;
pub use cmu_s0v1 as cmu;
pub use dac_s0v1 as dac;
pub use devinfo_s0v1 as devinfo;
pub use dma_s0v1 as dma;
pub use ebi_s0v1 as ebi;
pub use emu_s0v1 as emu;
pub use etm_s0v1 as etm;
pub use gpio_s0v1 as gpio;
pub use i2c_s0v1 as i2c;
pub use lcd_s0v1 as lcd;
pub use lesense_s0v1 as lesense;
pub use letimer_s0v1 as letimer;
pub use leuart_s0v1 as leuart;
pub use msc_s0v1 as msc;
pub use pcnt_s0v1 as pcnt;
pub use prs_s0v1 as prs;
pub use rmu_s0v1 as rmu;
pub use romtable_s0v1 as romtable;
pub use rtc_s0v1 as rtc;
pub use timer_s0v1 as timer;
pub use usart_s0v1 as usart;
pub use usb_s0v1 as usb;
pub use vcmp_s0v1 as vcmp;
pub use wdog_s0v1 as wdog;

/// Memory map (flash/RAM regions, from the CMSIS pdsc).
pub mod memory {
    pub const IROM1_BASE: usize = 0x00000000;
    pub const IROM1_SIZE: usize = 0x00100000;
    pub const IRAM1_BASE: usize = 0x20000000;
    pub const IRAM1_SIZE: usize = 0x00020000;
}

/// Typed peripheral instance constants.
///
/// The canonical unsuffixed name uses the non-secure address for a paired
/// TrustZone peripheral, and an explicit `_S` constant uses the secure SVD
/// address. Infix vendor names such as `_NS_HOST` remain unchanged.
pub const ACMP0: crate::acmp_s0v1::Acmp = unsafe { crate::acmp_s0v1::Acmp::from_ptr(0x40001000 as *mut ()) };
pub const ACMP1: crate::acmp_s0v1::Acmp = unsafe { crate::acmp_s0v1::Acmp::from_ptr(0x40001400 as *mut ()) };
pub const ADC0: crate::adc_s0v1::Adc = unsafe { crate::adc_s0v1::Adc::from_ptr(0x40002000 as *mut ()) };
pub const AES: crate::aes_s0v1::Aes = unsafe { crate::aes_s0v1::Aes::from_ptr(0x400E0000 as *mut ()) };
pub const BURTC: crate::burtc_s0v1::Burtc = unsafe { crate::burtc_s0v1::Burtc::from_ptr(0x40081000 as *mut ()) };
pub const CMU: crate::cmu_s0v1::Cmu = unsafe { crate::cmu_s0v1::Cmu::from_ptr(0x400C8000 as *mut ()) };
pub const DAC0: crate::dac_s0v1::Dac = unsafe { crate::dac_s0v1::Dac::from_ptr(0x40004000 as *mut ()) };
pub const DEVINFO: crate::devinfo_s0v1::Devinfo = unsafe { crate::devinfo_s0v1::Devinfo::from_ptr(0x0FE081B0 as *mut ()) };
pub const DMA: crate::dma_s0v1::Dma = unsafe { crate::dma_s0v1::Dma::from_ptr(0x400C2000 as *mut ()) };
pub const EBI: crate::ebi_s0v1::Ebi = unsafe { crate::ebi_s0v1::Ebi::from_ptr(0x40008000 as *mut ()) };
pub const EMU: crate::emu_s0v1::Emu = unsafe { crate::emu_s0v1::Emu::from_ptr(0x400C6000 as *mut ()) };
pub const ETM: crate::etm_s0v1::Etm = unsafe { crate::etm_s0v1::Etm::from_ptr(0xE0041000 as *mut ()) };
pub const GPIO: crate::gpio_s0v1::Gpio = unsafe { crate::gpio_s0v1::Gpio::from_ptr(0x40006000 as *mut ()) };
pub const I2C0: crate::i2c_s0v1::I2c = unsafe { crate::i2c_s0v1::I2c::from_ptr(0x4000A000 as *mut ()) };
pub const I2C1: crate::i2c_s0v1::I2c = unsafe { crate::i2c_s0v1::I2c::from_ptr(0x4000A400 as *mut ()) };
pub const LCD: crate::lcd_s0v1::Lcd = unsafe { crate::lcd_s0v1::Lcd::from_ptr(0x4008A000 as *mut ()) };
pub const LESENSE: crate::lesense_s0v1::Lesense = unsafe { crate::lesense_s0v1::Lesense::from_ptr(0x4008C000 as *mut ()) };
pub const LETIMER0: crate::letimer_s0v1::Letimer = unsafe { crate::letimer_s0v1::Letimer::from_ptr(0x40082000 as *mut ()) };
pub const LEUART0: crate::leuart_s0v1::Leuart = unsafe { crate::leuart_s0v1::Leuart::from_ptr(0x40084000 as *mut ()) };
pub const LEUART1: crate::leuart_s0v1::Leuart = unsafe { crate::leuart_s0v1::Leuart::from_ptr(0x40084400 as *mut ()) };
pub const MSC: crate::msc_s0v1::Msc = unsafe { crate::msc_s0v1::Msc::from_ptr(0x400C0000 as *mut ()) };
pub const PCNT0: crate::pcnt_s0v1::Pcnt = unsafe { crate::pcnt_s0v1::Pcnt::from_ptr(0x40086000 as *mut ()) };
pub const PCNT1: crate::pcnt_s0v1::Pcnt = unsafe { crate::pcnt_s0v1::Pcnt::from_ptr(0x40086400 as *mut ()) };
pub const PCNT2: crate::pcnt_s0v1::Pcnt = unsafe { crate::pcnt_s0v1::Pcnt::from_ptr(0x40086800 as *mut ()) };
pub const PRS: crate::prs_s0v1::Prs = unsafe { crate::prs_s0v1::Prs::from_ptr(0x400CC000 as *mut ()) };
pub const RMU: crate::rmu_s0v1::Rmu = unsafe { crate::rmu_s0v1::Rmu::from_ptr(0x400CA000 as *mut ()) };
pub const ROMTABLE: crate::romtable_s0v1::Romtable = unsafe { crate::romtable_s0v1::Romtable::from_ptr(0xE00FFFD0 as *mut ()) };
pub const RTC: crate::rtc_s0v1::Rtc = unsafe { crate::rtc_s0v1::Rtc::from_ptr(0x40080000 as *mut ()) };
pub const TIMER0: crate::timer_s0v1::Timer = unsafe { crate::timer_s0v1::Timer::from_ptr(0x40010000 as *mut ()) };
pub const TIMER1: crate::timer_s0v1::Timer = unsafe { crate::timer_s0v1::Timer::from_ptr(0x40010400 as *mut ()) };
pub const TIMER2: crate::timer_s0v1::Timer = unsafe { crate::timer_s0v1::Timer::from_ptr(0x40010800 as *mut ()) };
pub const TIMER3: crate::timer_s0v1::Timer = unsafe { crate::timer_s0v1::Timer::from_ptr(0x40010C00 as *mut ()) };
pub const UART0: crate::usart_s0v1::Usart = unsafe { crate::usart_s0v1::Usart::from_ptr(0x4000E000 as *mut ()) };
pub const UART1: crate::usart_s0v1::Usart = unsafe { crate::usart_s0v1::Usart::from_ptr(0x4000E400 as *mut ()) };
pub const USART0: crate::usart_s0v1::Usart = unsafe { crate::usart_s0v1::Usart::from_ptr(0x4000C000 as *mut ()) };
pub const USART1: crate::usart_s0v1::Usart = unsafe { crate::usart_s0v1::Usart::from_ptr(0x4000C400 as *mut ()) };
pub const USART2: crate::usart_s0v1::Usart = unsafe { crate::usart_s0v1::Usart::from_ptr(0x4000C800 as *mut ()) };
pub const USB: crate::usb_s0v1::Usb = unsafe { crate::usb_s0v1::Usb::from_ptr(0x400C4000 as *mut ()) };
pub const VCMP: crate::vcmp_s0v1::Vcmp = unsafe { crate::vcmp_s0v1::Vcmp::from_ptr(0x40000000 as *mut ()) };
pub const WDOG: crate::wdog_s0v1::Wdog = unsafe { crate::wdog_s0v1::Wdog::from_ptr(0x40088000 as *mut ()) };

/// GPIO port indices, as in the CMSIS `<family>_gpio.h`
/// `#define GPIO_PORTA 0`. Use as `GPIO.p_ctrl(gpio_port::PORTC)`.
pub mod gpio_port {
    pub const PORTA: usize = 0;
    pub const PORTB: usize = 1;
    pub const PORTC: usize = 2;
    pub const PORTD: usize = 3;
    pub const PORTE: usize = 4;
    pub const PORTF: usize = 5;
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u16)]
pub enum Interrupt {
    DMA = 0,
    GPIO_EVEN = 1,
    TIMER0 = 2,
    USART0_RX = 3,
    USART0_TX = 4,
    USB = 5,
    ACMP0 = 6,
    ADC0 = 7,
    DAC0 = 8,
    I2C0 = 9,
    I2C1 = 10,
    GPIO_ODD = 11,
    TIMER1 = 12,
    TIMER2 = 13,
    TIMER3 = 14,
    USART1_RX = 15,
    USART1_TX = 16,
    LESENSE = 17,
    USART2_RX = 18,
    USART2_TX = 19,
    UART0_RX = 20,
    UART0_TX = 21,
    UART1_RX = 22,
    UART1_TX = 23,
    LEUART0 = 24,
    LEUART1 = 25,
    LETIMER0 = 26,
    PCNT0 = 27,
    PCNT1 = 28,
    PCNT2 = 29,
    RTC = 30,
    BURTC = 31,
    CMU = 32,
    VCMP = 33,
    LCD = 34,
    MSC = 35,
    AES = 36,
    EBI = 37,
    EMU = 38,
}

unsafe impl cortex_m::interrupt::InterruptNumber for Interrupt {
    #[inline(always)]
    fn number(self) -> u16 { self as u16 }
}

#[cfg(feature = "rt")]
mod _vectors {
    unsafe extern "C" {
        fn DMA();
        fn GPIO_EVEN();
        fn TIMER0();
        fn USART0_RX();
        fn USART0_TX();
        fn USB();
        fn ACMP0();
        fn ADC0();
        fn DAC0();
        fn I2C0();
        fn I2C1();
        fn GPIO_ODD();
        fn TIMER1();
        fn TIMER2();
        fn TIMER3();
        fn USART1_RX();
        fn USART1_TX();
        fn LESENSE();
        fn USART2_RX();
        fn USART2_TX();
        fn UART0_RX();
        fn UART0_TX();
        fn UART1_RX();
        fn UART1_TX();
        fn LEUART0();
        fn LEUART1();
        fn LETIMER0();
        fn PCNT0();
        fn PCNT1();
        fn PCNT2();
        fn RTC();
        fn BURTC();
        fn CMU();
        fn VCMP();
        fn LCD();
        fn MSC();
        fn AES();
        fn EBI();
        fn EMU();
    }

    pub union Vector {
        _handler: unsafe extern "C" fn(),
        _reserved: u32,
    }

    #[unsafe(link_section = ".vector_table.interrupts")]
    #[unsafe(no_mangle)]
    pub static __INTERRUPTS: [Vector; 39] = [
        Vector { _handler: DMA },
        Vector { _handler: GPIO_EVEN },
        Vector { _handler: TIMER0 },
        Vector { _handler: USART0_RX },
        Vector { _handler: USART0_TX },
        Vector { _handler: USB },
        Vector { _handler: ACMP0 },
        Vector { _handler: ADC0 },
        Vector { _handler: DAC0 },
        Vector { _handler: I2C0 },
        Vector { _handler: I2C1 },
        Vector { _handler: GPIO_ODD },
        Vector { _handler: TIMER1 },
        Vector { _handler: TIMER2 },
        Vector { _handler: TIMER3 },
        Vector { _handler: USART1_RX },
        Vector { _handler: USART1_TX },
        Vector { _handler: LESENSE },
        Vector { _handler: USART2_RX },
        Vector { _handler: USART2_TX },
        Vector { _handler: UART0_RX },
        Vector { _handler: UART0_TX },
        Vector { _handler: UART1_RX },
        Vector { _handler: UART1_TX },
        Vector { _handler: LEUART0 },
        Vector { _handler: LEUART1 },
        Vector { _handler: LETIMER0 },
        Vector { _handler: PCNT0 },
        Vector { _handler: PCNT1 },
        Vector { _handler: PCNT2 },
        Vector { _handler: RTC },
        Vector { _handler: BURTC },
        Vector { _handler: CMU },
        Vector { _handler: VCMP },
        Vector { _handler: LCD },
        Vector { _handler: MSC },
        Vector { _handler: AES },
        Vector { _handler: EBI },
        Vector { _handler: EMU },
    ];
}

/// Number available in the NVIC for configuring priority.
pub const NVIC_PRIO_BITS: u8 = 3;

#[cfg(feature = "rt")]
pub use cortex_m_rt::interrupt;
#[cfg(feature = "rt")]
pub use Interrupt as interrupt;
