// Per-chip metadata. Generated for EFM32GG900F1024.
//
// Included from `pub mod metadata` in the metapac crate root;
// type names resolve to the surrounding module — see
// silabs-metapac-gen/res/metadata.rs.

pub static METADATA: Metadata = Metadata {
    name: "EFM32GG900F1024",
    core: "Cortex-M3",
    fpu: false,
    mpu: true,
    trustzone: false,
    series: Series::Series0,
    nvic_priority_bits: 3,
    memory: &[
        MemoryRegion { name: "IROM1", kind: MemoryRegionKind::Flash, address: 0x00000000, size: 0x00100000, settings: Some(FlashSettings { erase_size: 4096, write_size: 4, erase_value: 0xFF }) },
        MemoryRegion { name: "IRAM1", kind: MemoryRegionKind::Ram, address: 0x20000000, size: 0x00020000, settings: None },
    ],
    peripherals: &[
        Peripheral { name: "ACMP0", address: 0x40001000, secure_address: None, kind: "acmp", version: "s0v1", block: "Acmp", ir: &acmp_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "acmp0", address: 0x400C8044, bit: 9, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "ACMP0" }], dma_requests: &[], pins: &[] },
        Peripheral { name: "ACMP1", address: 0x40001400, secure_address: None, kind: "acmp", version: "s0v1", block: "Acmp", ir: &acmp_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "acmp1", address: 0x400C8044, bit: 10, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[], dma_requests: &[], pins: &[] },
        Peripheral { name: "ADC0", address: 0x40002000, secure_address: None, kind: "adc", version: "s0v1", block: "Adc", ir: &adc_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "adc0", address: 0x400C8044, bit: 16, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "ADC0" }], dma_requests: &[PeripheralDmaRequest { signal: "SINGLE", sourcesel: 8, sigsel: 0 }, PeripheralDmaRequest { signal: "SCAN", sourcesel: 8, sigsel: 1 }], pins: &[] },
        Peripheral { name: "AES", address: 0x400E0000, secure_address: None, kind: "aes", version: "s0v1", block: "Aes", ir: &aes_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfcoreclken0", field: "aes", address: 0x400C8040, bit: 1, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfcoreclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "AES" }], dma_requests: &[PeripheralDmaRequest { signal: "DATAWR", sourcesel: 49, sigsel: 0 }, PeripheralDmaRequest { signal: "XORDATAWR", sourcesel: 49, sigsel: 1 }, PeripheralDmaRequest { signal: "DATARD", sourcesel: 49, sigsel: 2 }, PeripheralDmaRequest { signal: "KEYWR", sourcesel: 49, sigsel: 3 }], pins: &[] },
        Peripheral { name: "BURTC", address: 0x40081000, secure_address: None, kind: "burtc", version: "s0v1", block: "Burtc", ir: &burtc_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: None, bus_enable: Some(ClockEnable { register: "hfcoreclken0", field: "le", address: 0x400C8040, bit: 4, sync_busy: None }), kernel_clock: None, prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "BURTC" }], dma_requests: &[], pins: &[] },
        Peripheral { name: "CMU", address: 0x400C8000, secure_address: None, kind: "cmu", version: "s0v1", block: "Cmu", ir: &cmu_s0v1::REGISTERS, cmu: None, interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "CMU" }], dma_requests: &[], pins: &[] },
        Peripheral { name: "DAC0", address: 0x40004000, secure_address: None, kind: "dac", version: "s0v1", block: "Dac", ir: &dac_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "dac0", address: 0x400C8044, bit: 17, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "DAC0" }], dma_requests: &[PeripheralDmaRequest { signal: "CH0", sourcesel: 10, sigsel: 0 }, PeripheralDmaRequest { signal: "CH1", sourcesel: 10, sigsel: 1 }], pins: &[] },
        Peripheral { name: "DEVINFO", address: 0x0FE081B0, secure_address: None, kind: "devinfo", version: "s0v1", block: "Devinfo", ir: &devinfo_s0v1::REGISTERS, cmu: None, interrupts: &[], dma_requests: &[], pins: &[] },
        Peripheral { name: "DMA", address: 0x400C2000, secure_address: None, kind: "dma", version: "s0v1", block: "Dma", ir: &dma_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfcoreclken0", field: "dma", address: 0x400C8040, bit: 0, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfcoreclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "DMA" }], dma_requests: &[], pins: &[] },
        Peripheral { name: "EBI", address: 0x40008000, secure_address: None, kind: "ebi", version: "s0v1", block: "Ebi", ir: &ebi_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfcoreclken0", field: "ebi", address: 0x400C8040, bit: 5, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfcoreclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "EBI" }], dma_requests: &[PeripheralDmaRequest { signal: "PXL0EMPTY", sourcesel: 51, sigsel: 0 }, PeripheralDmaRequest { signal: "PXL1EMPTY", sourcesel: 51, sigsel: 1 }, PeripheralDmaRequest { signal: "PXLFULL", sourcesel: 51, sigsel: 2 }, PeripheralDmaRequest { signal: "DDEMPTY", sourcesel: 51, sigsel: 3 }], pins: &[] },
        Peripheral { name: "EMU", address: 0x400C6000, secure_address: None, kind: "emu", version: "s0v1", block: "Emu", ir: &emu_s0v1::REGISTERS, cmu: None, interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "EMU" }], dma_requests: &[], pins: &[] },
        Peripheral { name: "ETM", address: 0xE0041000, secure_address: None, kind: "etm", version: "s0v1", block: "Etm", ir: &etm_s0v1::REGISTERS, cmu: None, interrupts: &[], dma_requests: &[], pins: &[] },
        Peripheral { name: "GPIO", address: 0x40006000, secure_address: None, kind: "gpio", version: "s0v1", block: "Gpio", ir: &gpio_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "gpio", address: 0x400C8044, bit: 13, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "EVEN", interrupt: "GPIO_EVEN" }, PeripheralInterrupt { signal: "ODD", interrupt: "GPIO_ODD" }], dma_requests: &[], pins: &[] },
        Peripheral { name: "I2C0", address: 0x4000A000, secure_address: None, kind: "i2c", version: "s0v1", block: "I2c", ir: &i2c_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "i2c0", address: 0x400C8044, bit: 11, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "I2C0" }], dma_requests: &[PeripheralDmaRequest { signal: "RXDATAV", sourcesel: 20, sigsel: 0 }, PeripheralDmaRequest { signal: "TXBL", sourcesel: 20, sigsel: 1 }], pins: &[] },
        Peripheral { name: "I2C1", address: 0x4000A400, secure_address: None, kind: "i2c", version: "s0v1", block: "I2c", ir: &i2c_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "i2c1", address: 0x400C8044, bit: 12, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "I2C1" }], dma_requests: &[PeripheralDmaRequest { signal: "RXDATAV", sourcesel: 21, sigsel: 0 }, PeripheralDmaRequest { signal: "TXBL", sourcesel: 21, sigsel: 1 }], pins: &[] },
        Peripheral { name: "LCD", address: 0x4008A000, secure_address: None, kind: "lcd", version: "s0v1", block: "Lcd", ir: &lcd_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "lfaclken0", field: "lcd", address: 0x400C8058, bit: 3, sync_busy: Some("lfaclken0") }), bus_enable: Some(ClockEnable { register: "hfcoreclken0", field: "le", address: 0x400C8040, bit: 4, sync_busy: None }), kernel_clock: Some(PeripheralCmuKernelClock::Clock("lfaclk")), prescaler: Some(PeripheralCmuRegister { register: "lfapresc0", field: "lcd", sync_busy: Some("lfapresc0") }) }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "LCD" }], dma_requests: &[], pins: &[] },
        Peripheral { name: "LESENSE", address: 0x4008C000, secure_address: None, kind: "lesense", version: "s0v1", block: "Lesense", ir: &lesense_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "lfaclken0", field: "lesense", address: 0x400C8058, bit: 0, sync_busy: Some("lfaclken0") }), bus_enable: Some(ClockEnable { register: "hfcoreclken0", field: "le", address: 0x400C8040, bit: 4, sync_busy: None }), kernel_clock: Some(PeripheralCmuKernelClock::Clock("lfaclk")), prescaler: Some(PeripheralCmuRegister { register: "lfapresc0", field: "lesense", sync_busy: Some("lfapresc0") }) }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "LESENSE" }], dma_requests: &[PeripheralDmaRequest { signal: "BUFDATAV", sourcesel: 50, sigsel: 0 }], pins: &[] },
        Peripheral { name: "LETIMER0", address: 0x40082000, secure_address: None, kind: "letimer", version: "s0v1", block: "Letimer", ir: &letimer_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "lfaclken0", field: "letimer0", address: 0x400C8058, bit: 2, sync_busy: Some("lfaclken0") }), bus_enable: Some(ClockEnable { register: "hfcoreclken0", field: "le", address: 0x400C8040, bit: 4, sync_busy: None }), kernel_clock: Some(PeripheralCmuKernelClock::Clock("lfaclk")), prescaler: Some(PeripheralCmuRegister { register: "lfapresc0", field: "letimer0", sync_busy: Some("lfapresc0") }) }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "LETIMER0" }], dma_requests: &[], pins: &[] },
        Peripheral { name: "LEUART0", address: 0x40084000, secure_address: None, kind: "leuart", version: "s0v1", block: "Leuart", ir: &leuart_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "lfbclken0", field: "leuart0", address: 0x400C8060, bit: 0, sync_busy: Some("lfbclken0") }), bus_enable: Some(ClockEnable { register: "hfcoreclken0", field: "le", address: 0x400C8040, bit: 4, sync_busy: None }), kernel_clock: Some(PeripheralCmuKernelClock::Clock("lfbclk")), prescaler: Some(PeripheralCmuRegister { register: "lfbpresc0", field: "leuart0", sync_busy: Some("lfbpresc0") }) }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "LEUART0" }], dma_requests: &[PeripheralDmaRequest { signal: "RXDATAV", sourcesel: 16, sigsel: 0 }, PeripheralDmaRequest { signal: "TXBL", sourcesel: 16, sigsel: 1 }, PeripheralDmaRequest { signal: "TXEMPTY", sourcesel: 16, sigsel: 2 }], pins: &[] },
        Peripheral { name: "LEUART1", address: 0x40084400, secure_address: None, kind: "leuart", version: "s0v1", block: "Leuart", ir: &leuart_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "lfbclken0", field: "leuart1", address: 0x400C8060, bit: 1, sync_busy: Some("lfbclken0") }), bus_enable: Some(ClockEnable { register: "hfcoreclken0", field: "le", address: 0x400C8040, bit: 4, sync_busy: None }), kernel_clock: Some(PeripheralCmuKernelClock::Clock("lfbclk")), prescaler: Some(PeripheralCmuRegister { register: "lfbpresc0", field: "leuart1", sync_busy: Some("lfbpresc0") }) }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "LEUART1" }], dma_requests: &[PeripheralDmaRequest { signal: "RXDATAV", sourcesel: 17, sigsel: 0 }, PeripheralDmaRequest { signal: "TXBL", sourcesel: 17, sigsel: 1 }, PeripheralDmaRequest { signal: "TXEMPTY", sourcesel: 17, sigsel: 2 }], pins: &[] },
        Peripheral { name: "MSC", address: 0x400C0000, secure_address: None, kind: "msc", version: "s0v1", block: "Msc", ir: &msc_s0v1::REGISTERS, cmu: None, interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "MSC" }], dma_requests: &[PeripheralDmaRequest { signal: "WDATA", sourcesel: 48, sigsel: 0 }], pins: &[] },
        Peripheral { name: "PCNT0", address: 0x40086000, secure_address: None, kind: "pcnt", version: "s0v1", block: "Pcnt", ir: &pcnt_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "pcntctrl", field: "pcnt0clken", address: 0x400C8078, bit: 0, sync_busy: None }), bus_enable: Some(ClockEnable { register: "hfcoreclken0", field: "le", address: 0x400C8040, bit: 4, sync_busy: None }), kernel_clock: Some(PeripheralCmuKernelClock::Mux(PeripheralCmuRegister { register: "pcntctrl", field: "pcnt0clksel", sync_busy: None })), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "PCNT0" }], dma_requests: &[], pins: &[] },
        Peripheral { name: "PCNT1", address: 0x40086400, secure_address: None, kind: "pcnt", version: "s0v1", block: "Pcnt", ir: &pcnt_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "pcntctrl", field: "pcnt1clken", address: 0x400C8078, bit: 2, sync_busy: None }), bus_enable: Some(ClockEnable { register: "hfcoreclken0", field: "le", address: 0x400C8040, bit: 4, sync_busy: None }), kernel_clock: Some(PeripheralCmuKernelClock::Mux(PeripheralCmuRegister { register: "pcntctrl", field: "pcnt1clksel", sync_busy: None })), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "PCNT1" }], dma_requests: &[], pins: &[] },
        Peripheral { name: "PCNT2", address: 0x40086800, secure_address: None, kind: "pcnt", version: "s0v1", block: "Pcnt", ir: &pcnt_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "pcntctrl", field: "pcnt2clken", address: 0x400C8078, bit: 4, sync_busy: None }), bus_enable: Some(ClockEnable { register: "hfcoreclken0", field: "le", address: 0x400C8040, bit: 4, sync_busy: None }), kernel_clock: Some(PeripheralCmuKernelClock::Mux(PeripheralCmuRegister { register: "pcntctrl", field: "pcnt2clksel", sync_busy: None })), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "PCNT2" }], dma_requests: &[], pins: &[] },
        Peripheral { name: "PRS", address: 0x400CC000, secure_address: None, kind: "prs", version: "s0v1", block: "Prs", ir: &prs_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "prs", address: 0x400C8044, bit: 15, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[], dma_requests: &[], pins: &[] },
        Peripheral { name: "RMU", address: 0x400CA000, secure_address: None, kind: "rmu", version: "s0v1", block: "Rmu", ir: &rmu_s0v1::REGISTERS, cmu: None, interrupts: &[], dma_requests: &[], pins: &[] },
        Peripheral { name: "ROMTABLE", address: 0xE00FFFD0, secure_address: None, kind: "romtable", version: "s0v1", block: "Romtable", ir: &romtable_s0v1::REGISTERS, cmu: None, interrupts: &[], dma_requests: &[], pins: &[] },
        Peripheral { name: "RTC", address: 0x40080000, secure_address: None, kind: "rtc", version: "s0v1", block: "Rtc", ir: &rtc_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "lfaclken0", field: "rtc", address: 0x400C8058, bit: 1, sync_busy: Some("lfaclken0") }), bus_enable: Some(ClockEnable { register: "hfcoreclken0", field: "le", address: 0x400C8040, bit: 4, sync_busy: None }), kernel_clock: Some(PeripheralCmuKernelClock::Clock("lfaclk")), prescaler: Some(PeripheralCmuRegister { register: "lfapresc0", field: "rtc", sync_busy: Some("lfapresc0") }) }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "RTC" }], dma_requests: &[], pins: &[] },
        Peripheral { name: "TIMER0", address: 0x40010000, secure_address: None, kind: "timer", version: "s0v1", block: "Timer", ir: &timer_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "timer0", address: 0x400C8044, bit: 5, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "TIMER0" }], dma_requests: &[PeripheralDmaRequest { signal: "UFOF", sourcesel: 24, sigsel: 0 }, PeripheralDmaRequest { signal: "CC0", sourcesel: 24, sigsel: 1 }, PeripheralDmaRequest { signal: "CC1", sourcesel: 24, sigsel: 2 }, PeripheralDmaRequest { signal: "CC2", sourcesel: 24, sigsel: 3 }], pins: &[] },
        Peripheral { name: "TIMER1", address: 0x40010400, secure_address: None, kind: "timer", version: "s0v1", block: "Timer", ir: &timer_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "timer1", address: 0x400C8044, bit: 6, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "TIMER1" }], dma_requests: &[PeripheralDmaRequest { signal: "UFOF", sourcesel: 25, sigsel: 0 }, PeripheralDmaRequest { signal: "CC0", sourcesel: 25, sigsel: 1 }, PeripheralDmaRequest { signal: "CC1", sourcesel: 25, sigsel: 2 }, PeripheralDmaRequest { signal: "CC2", sourcesel: 25, sigsel: 3 }], pins: &[] },
        Peripheral { name: "TIMER2", address: 0x40010800, secure_address: None, kind: "timer", version: "s0v1", block: "Timer", ir: &timer_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "timer2", address: 0x400C8044, bit: 7, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "TIMER2" }], dma_requests: &[PeripheralDmaRequest { signal: "UFOF", sourcesel: 26, sigsel: 0 }, PeripheralDmaRequest { signal: "CC0", sourcesel: 26, sigsel: 1 }, PeripheralDmaRequest { signal: "CC1", sourcesel: 26, sigsel: 2 }, PeripheralDmaRequest { signal: "CC2", sourcesel: 26, sigsel: 3 }], pins: &[] },
        Peripheral { name: "TIMER3", address: 0x40010C00, secure_address: None, kind: "timer", version: "s0v1", block: "Timer", ir: &timer_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "timer3", address: 0x400C8044, bit: 8, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "TIMER3" }], dma_requests: &[PeripheralDmaRequest { signal: "UFOF", sourcesel: 27, sigsel: 0 }, PeripheralDmaRequest { signal: "CC0", sourcesel: 27, sigsel: 1 }, PeripheralDmaRequest { signal: "CC1", sourcesel: 27, sigsel: 2 }, PeripheralDmaRequest { signal: "CC2", sourcesel: 27, sigsel: 3 }], pins: &[] },
        Peripheral { name: "UART0", address: 0x4000E000, secure_address: None, kind: "usart", version: "s0v1", block: "Usart", ir: &usart_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "uart0", address: 0x400C8044, bit: 3, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "RX", interrupt: "UART0_RX" }, PeripheralInterrupt { signal: "TX", interrupt: "UART0_TX" }], dma_requests: &[PeripheralDmaRequest { signal: "RXDATAV", sourcesel: 44, sigsel: 0 }, PeripheralDmaRequest { signal: "TXBL", sourcesel: 44, sigsel: 1 }, PeripheralDmaRequest { signal: "TXEMPTY", sourcesel: 44, sigsel: 2 }], pins: &[] },
        Peripheral { name: "UART1", address: 0x4000E400, secure_address: None, kind: "usart", version: "s0v1", block: "Usart", ir: &usart_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "uart1", address: 0x400C8044, bit: 4, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "RX", interrupt: "UART1_RX" }, PeripheralInterrupt { signal: "TX", interrupt: "UART1_TX" }], dma_requests: &[PeripheralDmaRequest { signal: "RXDATAV", sourcesel: 45, sigsel: 0 }, PeripheralDmaRequest { signal: "TXBL", sourcesel: 45, sigsel: 1 }, PeripheralDmaRequest { signal: "TXEMPTY", sourcesel: 45, sigsel: 2 }], pins: &[] },
        Peripheral { name: "USART0", address: 0x4000C000, secure_address: None, kind: "usart", version: "s0v1", block: "Usart", ir: &usart_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "usart0", address: 0x400C8044, bit: 0, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "RX", interrupt: "USART0_RX" }, PeripheralInterrupt { signal: "TX", interrupt: "USART0_TX" }], dma_requests: &[PeripheralDmaRequest { signal: "RXDATAV", sourcesel: 12, sigsel: 0 }, PeripheralDmaRequest { signal: "TXBL", sourcesel: 12, sigsel: 1 }, PeripheralDmaRequest { signal: "TXEMPTY", sourcesel: 12, sigsel: 2 }], pins: &[] },
        Peripheral { name: "USART1", address: 0x4000C400, secure_address: None, kind: "usart", version: "s0v1", block: "Usart", ir: &usart_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "usart1", address: 0x400C8044, bit: 1, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "RX", interrupt: "USART1_RX" }, PeripheralInterrupt { signal: "TX", interrupt: "USART1_TX" }], dma_requests: &[PeripheralDmaRequest { signal: "RXDATAV", sourcesel: 13, sigsel: 0 }, PeripheralDmaRequest { signal: "TXBL", sourcesel: 13, sigsel: 1 }, PeripheralDmaRequest { signal: "TXEMPTY", sourcesel: 13, sigsel: 2 }, PeripheralDmaRequest { signal: "RXDATAVRIGHT", sourcesel: 13, sigsel: 3 }, PeripheralDmaRequest { signal: "TXBLRIGHT", sourcesel: 13, sigsel: 4 }], pins: &[] },
        Peripheral { name: "USART2", address: 0x4000C800, secure_address: None, kind: "usart", version: "s0v1", block: "Usart", ir: &usart_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "usart2", address: 0x400C8044, bit: 2, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "RX", interrupt: "USART2_RX" }, PeripheralInterrupt { signal: "TX", interrupt: "USART2_TX" }], dma_requests: &[PeripheralDmaRequest { signal: "RXDATAV", sourcesel: 14, sigsel: 0 }, PeripheralDmaRequest { signal: "TXBL", sourcesel: 14, sigsel: 1 }, PeripheralDmaRequest { signal: "TXEMPTY", sourcesel: 14, sigsel: 2 }, PeripheralDmaRequest { signal: "RXDATAVRIGHT", sourcesel: 14, sigsel: 3 }, PeripheralDmaRequest { signal: "TXBLRIGHT", sourcesel: 14, sigsel: 4 }], pins: &[] },
        Peripheral { name: "USB", address: 0x400C4000, secure_address: None, kind: "usb", version: "s0v1", block: "Usb", ir: &usb_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfcoreclken0", field: "usb", address: 0x400C8040, bit: 3, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfcoreclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "USB" }], dma_requests: &[], pins: &[] },
        Peripheral { name: "VCMP", address: 0x40000000, secure_address: None, kind: "vcmp", version: "s0v1", block: "Vcmp", ir: &vcmp_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: Some(ClockEnable { register: "hfperclken0", field: "vcmp", address: 0x400C8044, bit: 14, sync_busy: None }), bus_enable: None, kernel_clock: Some(PeripheralCmuKernelClock::Clock("hfperclk")), prescaler: None }), interrupts: &[PeripheralInterrupt { signal: "GLOBAL", interrupt: "VCMP" }], dma_requests: &[], pins: &[] },
        Peripheral { name: "WDOG", address: 0x40088000, secure_address: None, kind: "wdog", version: "s0v1", block: "Wdog", ir: &wdog_s0v1::REGISTERS, cmu: Some(PeripheralCmu { enable: None, bus_enable: Some(ClockEnable { register: "hfcoreclken0", field: "le", address: 0x400C8040, bit: 4, sync_busy: None }), kernel_clock: None, prescaler: None }), interrupts: &[], dma_requests: &[], pins: &[] },
    ],
    interrupts: &[
        Interrupt { name: "DMA", number: 0 },
        Interrupt { name: "GPIO_EVEN", number: 1 },
        Interrupt { name: "TIMER0", number: 2 },
        Interrupt { name: "USART0_RX", number: 3 },
        Interrupt { name: "USART0_TX", number: 4 },
        Interrupt { name: "USB", number: 5 },
        Interrupt { name: "ACMP0", number: 6 },
        Interrupt { name: "ADC0", number: 7 },
        Interrupt { name: "DAC0", number: 8 },
        Interrupt { name: "I2C0", number: 9 },
        Interrupt { name: "I2C1", number: 10 },
        Interrupt { name: "GPIO_ODD", number: 11 },
        Interrupt { name: "TIMER1", number: 12 },
        Interrupt { name: "TIMER2", number: 13 },
        Interrupt { name: "TIMER3", number: 14 },
        Interrupt { name: "USART1_RX", number: 15 },
        Interrupt { name: "USART1_TX", number: 16 },
        Interrupt { name: "LESENSE", number: 17 },
        Interrupt { name: "USART2_RX", number: 18 },
        Interrupt { name: "USART2_TX", number: 19 },
        Interrupt { name: "UART0_RX", number: 20 },
        Interrupt { name: "UART0_TX", number: 21 },
        Interrupt { name: "UART1_RX", number: 22 },
        Interrupt { name: "UART1_TX", number: 23 },
        Interrupt { name: "LEUART0", number: 24 },
        Interrupt { name: "LEUART1", number: 25 },
        Interrupt { name: "LETIMER0", number: 26 },
        Interrupt { name: "PCNT0", number: 27 },
        Interrupt { name: "PCNT1", number: 28 },
        Interrupt { name: "PCNT2", number: 29 },
        Interrupt { name: "RTC", number: 30 },
        Interrupt { name: "BURTC", number: 31 },
        Interrupt { name: "CMU", number: 32 },
        Interrupt { name: "VCMP", number: 33 },
        Interrupt { name: "LCD", number: 34 },
        Interrupt { name: "MSC", number: 35 },
        Interrupt { name: "AES", number: 36 },
        Interrupt { name: "EBI", number: 37 },
        Interrupt { name: "EMU", number: 38 },
    ],
    pins: &[
        Pin { name: "PA0", port: 0, pin: 0, em2: None },
        Pin { name: "PA1", port: 0, pin: 1, em2: None },
        Pin { name: "PA2", port: 0, pin: 2, em2: None },
        Pin { name: "PA3", port: 0, pin: 3, em2: None },
        Pin { name: "PA4", port: 0, pin: 4, em2: None },
        Pin { name: "PA5", port: 0, pin: 5, em2: None },
        Pin { name: "PA6", port: 0, pin: 6, em2: None },
        Pin { name: "PA7", port: 0, pin: 7, em2: None },
        Pin { name: "PA8", port: 0, pin: 8, em2: None },
        Pin { name: "PA9", port: 0, pin: 9, em2: None },
        Pin { name: "PA10", port: 0, pin: 10, em2: None },
        Pin { name: "PA11", port: 0, pin: 11, em2: None },
        Pin { name: "PA12", port: 0, pin: 12, em2: None },
        Pin { name: "PA13", port: 0, pin: 13, em2: None },
        Pin { name: "PA14", port: 0, pin: 14, em2: None },
        Pin { name: "PA15", port: 0, pin: 15, em2: None },
        Pin { name: "PB0", port: 1, pin: 0, em2: None },
        Pin { name: "PB1", port: 1, pin: 1, em2: None },
        Pin { name: "PB2", port: 1, pin: 2, em2: None },
        Pin { name: "PB3", port: 1, pin: 3, em2: None },
        Pin { name: "PB4", port: 1, pin: 4, em2: None },
        Pin { name: "PB5", port: 1, pin: 5, em2: None },
        Pin { name: "PB6", port: 1, pin: 6, em2: None },
        Pin { name: "PB7", port: 1, pin: 7, em2: None },
        Pin { name: "PB8", port: 1, pin: 8, em2: None },
        Pin { name: "PB9", port: 1, pin: 9, em2: None },
        Pin { name: "PB10", port: 1, pin: 10, em2: None },
        Pin { name: "PB11", port: 1, pin: 11, em2: None },
        Pin { name: "PB12", port: 1, pin: 12, em2: None },
        Pin { name: "PB13", port: 1, pin: 13, em2: None },
        Pin { name: "PB14", port: 1, pin: 14, em2: None },
        Pin { name: "PB15", port: 1, pin: 15, em2: None },
        Pin { name: "PC0", port: 2, pin: 0, em2: None },
        Pin { name: "PC1", port: 2, pin: 1, em2: None },
        Pin { name: "PC2", port: 2, pin: 2, em2: None },
        Pin { name: "PC3", port: 2, pin: 3, em2: None },
        Pin { name: "PC4", port: 2, pin: 4, em2: None },
        Pin { name: "PC5", port: 2, pin: 5, em2: None },
        Pin { name: "PC6", port: 2, pin: 6, em2: None },
        Pin { name: "PC7", port: 2, pin: 7, em2: None },
        Pin { name: "PC8", port: 2, pin: 8, em2: None },
        Pin { name: "PC9", port: 2, pin: 9, em2: None },
        Pin { name: "PC10", port: 2, pin: 10, em2: None },
        Pin { name: "PC11", port: 2, pin: 11, em2: None },
        Pin { name: "PC12", port: 2, pin: 12, em2: None },
        Pin { name: "PC13", port: 2, pin: 13, em2: None },
        Pin { name: "PC14", port: 2, pin: 14, em2: None },
        Pin { name: "PC15", port: 2, pin: 15, em2: None },
        Pin { name: "PD0", port: 3, pin: 0, em2: None },
        Pin { name: "PD1", port: 3, pin: 1, em2: None },
        Pin { name: "PD2", port: 3, pin: 2, em2: None },
        Pin { name: "PD3", port: 3, pin: 3, em2: None },
        Pin { name: "PD4", port: 3, pin: 4, em2: None },
        Pin { name: "PD5", port: 3, pin: 5, em2: None },
        Pin { name: "PD6", port: 3, pin: 6, em2: None },
        Pin { name: "PD7", port: 3, pin: 7, em2: None },
        Pin { name: "PD8", port: 3, pin: 8, em2: None },
        Pin { name: "PD9", port: 3, pin: 9, em2: None },
        Pin { name: "PD10", port: 3, pin: 10, em2: None },
        Pin { name: "PD11", port: 3, pin: 11, em2: None },
        Pin { name: "PD12", port: 3, pin: 12, em2: None },
        Pin { name: "PD13", port: 3, pin: 13, em2: None },
        Pin { name: "PD14", port: 3, pin: 14, em2: None },
        Pin { name: "PD15", port: 3, pin: 15, em2: None },
        Pin { name: "PE0", port: 4, pin: 0, em2: None },
        Pin { name: "PE1", port: 4, pin: 1, em2: None },
        Pin { name: "PE2", port: 4, pin: 2, em2: None },
        Pin { name: "PE3", port: 4, pin: 3, em2: None },
        Pin { name: "PE4", port: 4, pin: 4, em2: None },
        Pin { name: "PE5", port: 4, pin: 5, em2: None },
        Pin { name: "PE6", port: 4, pin: 6, em2: None },
        Pin { name: "PE7", port: 4, pin: 7, em2: None },
        Pin { name: "PE8", port: 4, pin: 8, em2: None },
        Pin { name: "PE9", port: 4, pin: 9, em2: None },
        Pin { name: "PE10", port: 4, pin: 10, em2: None },
        Pin { name: "PE11", port: 4, pin: 11, em2: None },
        Pin { name: "PE12", port: 4, pin: 12, em2: None },
        Pin { name: "PE13", port: 4, pin: 13, em2: None },
        Pin { name: "PE14", port: 4, pin: 14, em2: None },
        Pin { name: "PE15", port: 4, pin: 15, em2: None },
        Pin { name: "PF0", port: 5, pin: 0, em2: None },
        Pin { name: "PF1", port: 5, pin: 1, em2: None },
        Pin { name: "PF2", port: 5, pin: 2, em2: None },
        Pin { name: "PF3", port: 5, pin: 3, em2: None },
        Pin { name: "PF4", port: 5, pin: 4, em2: None },
        Pin { name: "PF5", port: 5, pin: 5, em2: None },
        Pin { name: "PF6", port: 5, pin: 6, em2: None },
        Pin { name: "PF7", port: 5, pin: 7, em2: None },
        Pin { name: "PF8", port: 5, pin: 8, em2: None },
        Pin { name: "PF9", port: 5, pin: 9, em2: None },
        Pin { name: "PF10", port: 5, pin: 10, em2: None },
        Pin { name: "PF11", port: 5, pin: 11, em2: None },
        Pin { name: "PF12", port: 5, pin: 12, em2: None },
        Pin { name: "PF13", port: 5, pin: 13, em2: None },
        Pin { name: "PF14", port: 5, pin: 14, em2: None },
        Pin { name: "PF15", port: 5, pin: 15, em2: None },
    ],
    dma_channel_count: 12,
    clocks: &["hfcoreclk", "hfperclk", "lfaclk", "lfbclk", "pcnts0"],
};

// Per-kind IR statics (chiptool IR snapshots).
#[path = "../../registers/acmp_s0v1.rs"]
pub mod acmp_s0v1;
#[path = "../../registers/adc_s0v1.rs"]
pub mod adc_s0v1;
#[path = "../../registers/aes_s0v1.rs"]
pub mod aes_s0v1;
#[path = "../../registers/burtc_s0v1.rs"]
pub mod burtc_s0v1;
#[path = "../../registers/cmu_s0v1.rs"]
pub mod cmu_s0v1;
#[path = "../../registers/dac_s0v1.rs"]
pub mod dac_s0v1;
#[path = "../../registers/devinfo_s0v1.rs"]
pub mod devinfo_s0v1;
#[path = "../../registers/dma_s0v1.rs"]
pub mod dma_s0v1;
#[path = "../../registers/ebi_s0v1.rs"]
pub mod ebi_s0v1;
#[path = "../../registers/emu_s0v1.rs"]
pub mod emu_s0v1;
#[path = "../../registers/etm_s0v1.rs"]
pub mod etm_s0v1;
#[path = "../../registers/gpio_s0v1.rs"]
pub mod gpio_s0v1;
#[path = "../../registers/i2c_s0v1.rs"]
pub mod i2c_s0v1;
#[path = "../../registers/lcd_s0v1.rs"]
pub mod lcd_s0v1;
#[path = "../../registers/lesense_s0v1.rs"]
pub mod lesense_s0v1;
#[path = "../../registers/letimer_s0v1.rs"]
pub mod letimer_s0v1;
#[path = "../../registers/leuart_s0v1.rs"]
pub mod leuart_s0v1;
#[path = "../../registers/msc_s0v1.rs"]
pub mod msc_s0v1;
#[path = "../../registers/pcnt_s0v1.rs"]
pub mod pcnt_s0v1;
#[path = "../../registers/prs_s0v1.rs"]
pub mod prs_s0v1;
#[path = "../../registers/rmu_s0v1.rs"]
pub mod rmu_s0v1;
#[path = "../../registers/romtable_s0v1.rs"]
pub mod romtable_s0v1;
#[path = "../../registers/rtc_s0v1.rs"]
pub mod rtc_s0v1;
#[path = "../../registers/timer_s0v1.rs"]
pub mod timer_s0v1;
#[path = "../../registers/usart_s0v1.rs"]
pub mod usart_s0v1;
#[path = "../../registers/usb_s0v1.rs"]
pub mod usb_s0v1;
#[path = "../../registers/vcmp_s0v1.rs"]
pub mod vcmp_s0v1;
#[path = "../../registers/wdog_s0v1.rs"]
pub mod wdog_s0v1;
