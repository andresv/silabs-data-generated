# silabs-data generated output

This repo contains generated output for [`silabs-data`](https://github.com/andresv/silabs-data). See the `silabs-data` README for the full pipeline description.

## Silabs Peripheral Support Matrix

The following table shows which peripheral versions are supported across EFR32 / EFM32 families.

## Peripheral support by family

| Peripheral | FG25 | GG | MG22 | MG24 | MG26 | PG26 |
|------------|--------|--------|--------|--------|--------|--------|
| [ACMP](#acmp) | s2v3 | s0v1 | | s2v2 | s2v2 | s2v2 |
| [ADC](#adc) | | s0v1 | | | | |
| [AES](#aes) | | s0v1 | | | | |
| [AMUXCP](#amuxcp) | | | | | s2v2 | |
| [BUFC](#bufc) | s2v3 | | | | | |
| [BURAM](#buram) | s2v0 | | s2v0 | s2v0 | s2v0 | s2v0 |
| [BURTC](#burtc) | s2v1 | s0v1 | s2v0 | s2v1 | s2v1 | s2v1 |
| [CMU](#cmu) | s2v4 | s0v1 | s2v1 | s2v3 | s2v7 | s2v7 |
| [CRYPTOACC](#cryptoacc) | | | s2v1 | | | |
| [CRYPTOACC_NS_PKCTRL](#cryptoacc_ns_pkctrl) | | | s2v1 | | | |
| [CRYPTOACC_NS_RNGCTRL](#cryptoacc_ns_rngctrl) | | | s2v1 | | | |
| [CRYPTOACC_S_PKCTRL](#cryptoacc_s_pkctrl) | | | s2v1 | | | |
| [CRYPTOACC_S_RNGCTRL](#cryptoacc_s_rngctrl) | | | s2v1 | | | |
| [DAC](#dac) | | s0v1 | | | | |
| [DCDC](#dcdc) | s2v4 | | s2v0 | s2v2 | s2v2 | s2v2 |
| [DEVINFO](#devinfo) | s2v18 | s0v1 | s2v1 | s2v0_mg24 | s2v0_mg26 | s2v0_mg26 |
| [DMA](#dma) | | s0v1 | | | | |
| [DMEM](#dmem) | s2v2 | | | s2v2 | s2v2 | s2v2 |
| [DPLL](#dpll) | s2v1 | | s2v0 | s2v1 | s2v1 | s2v1 |
| [EBI](#ebi) | | s0v1 | | | | |
| [EMU](#emu) | s2v4 | s0v1 | s2v8 | s2v3 | s2v3 | s2v3 |
| [ETAMPDET](#etampdet) | s2v1 | | | | | |
| [ETM](#etm) | | s0v1 | | | | |
| [EUART](#euart) | | | s2v0 | | | |
| [EUSART](#eusart) | s2v2 | | | s2v2 | s2v2 | s2v2 |
| [FSRCO](#fsrco) | s2v0 | | s2v1 | s2v0 | s2v0 | s2v0 |
| [GPCRC](#gpcrc) | s2v0 | | s2v0 | s2v0 | s2v0 | s2v0 |
| [GPIO](#gpio) | s2v4 | s0v1 | s2v1 | s2v3 | s2v7 | s2v7 |
| [HFRCO](#hfrco) | s2v2 | | s2v1 | s2v2 | s2v2 | s2v2 |
| [HFRCOEM](#hfrcoem) | s2v2 | | | s2v2 | s2v2 | s2v2 |
| [HFXO](#hfxo) | s2v4 | | s2v2 | s2v3 | s2v3 | s2v3 |
| [HOSTMAILBOX](#hostmailbox) | s2v0 | | | s2v0 | s2v0 | s2v0 |
| [I2C](#i2c) | s2v0 | s0v1 | s2v0 | s2v0 | s2v0 | s2v0 |
| [IADC](#iadc) | s2v3 | | s2v1 | s2v3 | s2v3 | s2v3 |
| [ICACHE](#icache) | s2v0 | | s2v0 | s2v0 | s2v0 | s2v0 |
| [KEYSCAN](#keyscan) | | | | s2v1 | s2v1 | s2v1 |
| [LCD](#lcd) | | s0v1 | | | s2v3 | s2v3 |
| [LCDRF](#lcdrf) | | | | | s2v0 | s2v0 |
| [LDMA](#ldma) | s2v1 | | s2v0 | s2v0 | s2v0 | s2v0 |
| [LDMAXBAR](#ldmaxbar) | s2v4 | | s2v1 | s2v3 | s2v7 | s2v7 |
| [LESENSE](#lesense) | s2v1 | s0v1 | | | | |
| [LETIMER](#letimer) | s2v1 | s0v1 | s2v0 | s2v1 | s2v1 | s2v1 |
| [LEUART](#leuart) | | s0v1 | | | | |
| [LFRCO](#lfrco) | s2v0 | | s2v3 | s2v2 | s2v2 | s2v2 |
| [LFXO](#lfxo) | s2v1 | | s2v0 | s2v1 | s2v1 | s2v1 |
| [MPAHBRAM](#mpahbram) | s2v2 | | | | | |
| [MSC](#msc) | s2v4 | s0v1 | s2v8 | s2v3 | s2v9 | s2v9 |
| [MVP](#mvp) | | | | s2v1 | s2v2 | s2v2 |
| [PCNT](#pcnt) | s2v1 | s0v1 | | s2v1 | s2v1 | s2v1 |
| [PDM](#pdm) | | | s2v0 | | | |
| [PFMXPPRF](#pfmxpprf) | s2v0 | | | | | |
| [PRORTC](#prortc) | | | s2v1 | | | |
| [PRS](#prs) | s2v4 | s0v1 | s2v1 | s2v3 | s2v6 | s2v6 |
| [RADIOAES](#radioaes) | s2v1 | | s2v1 | s2v1 | s2v1 | |
| [RFFPLL](#rffpll) | s2v1 | | | | | |
| [RMU](#rmu) | | s0v1 | | | | |
| [ROMTABLE](#romtable) | | s0v1 | | | | |
| [RTC](#rtc) | | s0v1 | | | | |
| [RTCC](#rtcc) | | | s2v1 | | | |
| [SCRATCHPAD](#scratchpad) | s2v0 | | | s2v0 | | |
| [SEMAILBOX_NS_HOST](#semailbox_ns_host) | s2v1 | | | s2v1 | s2v1 | s2v1 |
| [SEMAILBOX_S_HOST](#semailbox_s_host) | s2v1 | | | s2v1 | s2v1 | s2v1 |
| [SMU](#smu) | s2v4 | | s2v1 | s2v3 | s2v7 | s2v7 |
| [SMU_NS_CFGNS](#smu_ns_cfgns) | s2v4 | | s2v1 | s2v3 | s2v7 | s2v7 |
| [SMU_S_CFGNS](#smu_s_cfgns) | s2v4 | | s2v1 | s2v3 | s2v7 | s2v7 |
| [SYSCFG](#syscfg) | s2v4 | | s2v8 | s2v3 | s2v9 | s2v9 |
| [SYSCFG_NS_CFGNS](#syscfg_ns_cfgns) | s2v4 | | s2v8 | s2v3 | s2v9 | s2v9 |
| [SYSCFG_S_CFGNS](#syscfg_s_cfgns) | s2v4 | | s2v8 | s2v3 | s2v9 | s2v9 |
| [SYSRTC](#sysrtc) | s2v1 | | | s2v1 | s2v1 | s2v1 |
| [TIMER](#timer) | s2v1 | s0v1 | s2v0 | s2v1 | s2v1 | s2v1 |
| [ULFRCO](#ulfrco) | s2v1 | | s2v0 | s2v1 | s2v1 | s2v1 |
| [USART](#usart) | | s0v1 | s2v0 | s2v0 | s2v0 | s2v0 |
| [USB](#usb) | | s0v1 | | | | |
| [USBAHB_NS_AHBS](#usbahb_ns_ahbs) | s2v1 | | | | | |
| [USBAHB_S_AHBS](#usbahb_s_ahbs) | s2v1 | | | | | |
| [USBPLL](#usbpll) | s2v1 | | | | | |
| [USB_NS_APBS](#usb_ns_apbs) | s2v1 | | | | | |
| [USB_S_APBS](#usb_s_apbs) | s2v1 | | | | | |
| [USERDATA](#userdata) | s2v1 | | s2v1 | s2v1 | s2v1 | s2v1 |
| [VCMP](#vcmp) | | s0v1 | | | | |
| [VDAC](#vdac) | s2v2 | | | s2v2 | s2v2 | s2v2 |
| [WDOG](#wdog) | s2v1 | s0v1 | s2v0 | s2v1 | s2v1 | s2v1 |

## Detailed peripheral information

### ACMP

**Versions by family:**

- **s0v1**: GG
- **s2v2**: MG24, MG26, PG26
- **s2v3**: FG25

### ADC

**Versions by family:**

- **s0v1**: GG

### AES

**Versions by family:**

- **s0v1**: GG

### AMUXCP

**Versions by family:**

- **s2v2**: MG26

### BUFC

**Versions by family:**

- **s2v3**: FG25

### BURAM

**Versions by family:**

- **s2v0**: FG25, MG22, MG24, MG26, PG26

### BURTC

**Versions by family:**

- **s0v1**: GG
- **s2v0**: MG22
- **s2v1**: FG25, MG24, MG26, PG26

### CMU

**Versions by family:**

- **s0v1**: GG
- **s2v1**: MG22
- **s2v3**: MG24
- **s2v4**: FG25
- **s2v7**: MG26, PG26

### CRYPTOACC

**Versions by family:**

- **s2v1**: MG22

### CRYPTOACC_NS_PKCTRL

**Versions by family:**

- **s2v1**: MG22

### CRYPTOACC_NS_RNGCTRL

**Versions by family:**

- **s2v1**: MG22

### CRYPTOACC_S_PKCTRL

**Versions by family:**

- **s2v1**: MG22

### CRYPTOACC_S_RNGCTRL

**Versions by family:**

- **s2v1**: MG22

### DAC

**Versions by family:**

- **s0v1**: GG

### DCDC

**Versions by family:**

- **s2v0**: MG22
- **s2v2**: MG24, MG26, PG26
- **s2v4**: FG25

### DEVINFO

**Versions by family:**

- **s0v1**: GG
- **s2v0_mg24**: MG24
- **s2v0_mg26**: MG26, PG26
- **s2v1**: MG22
- **s2v18**: FG25

### DMA

**Versions by family:**

- **s0v1**: GG

### DMEM

**Versions by family:**

- **s2v2**: FG25, MG24, MG26, PG26

### DPLL

**Versions by family:**

- **s2v0**: MG22
- **s2v1**: FG25, MG24, MG26, PG26

### EBI

**Versions by family:**

- **s0v1**: GG

### EMU

**Versions by family:**

- **s0v1**: GG
- **s2v3**: MG24, MG26, PG26
- **s2v4**: FG25
- **s2v8**: MG22

### ETAMPDET

**Versions by family:**

- **s2v1**: FG25

### ETM

**Versions by family:**

- **s0v1**: GG

### EUART

**Versions by family:**

- **s2v0**: MG22

### EUSART

**Versions by family:**

- **s2v2**: FG25, MG24, MG26, PG26

### FSRCO

**Versions by family:**

- **s2v0**: FG25, MG24, MG26, PG26
- **s2v1**: MG22

### GPCRC

**Versions by family:**

- **s2v0**: FG25, MG22, MG24, MG26, PG26

### GPIO

**Versions by family:**

- **s0v1**: GG
- **s2v1**: MG22
- **s2v3**: MG24
- **s2v4**: FG25
- **s2v7**: MG26, PG26

### HFRCO

**Versions by family:**

- **s2v1**: MG22
- **s2v2**: FG25, MG24, MG26, PG26

### HFRCOEM

**Versions by family:**

- **s2v2**: FG25, MG24, MG26, PG26

### HFXO

**Versions by family:**

- **s2v2**: MG22
- **s2v3**: MG24, MG26, PG26
- **s2v4**: FG25

### HOSTMAILBOX

**Versions by family:**

- **s2v0**: FG25, MG24, MG26, PG26

### I2C

**Versions by family:**

- **s0v1**: GG
- **s2v0**: FG25, MG22, MG24, MG26, PG26

### IADC

**Versions by family:**

- **s2v1**: MG22
- **s2v3**: FG25, MG24, MG26, PG26

### ICACHE

**Versions by family:**

- **s2v0**: FG25, MG22, MG24, MG26, PG26

### KEYSCAN

**Versions by family:**

- **s2v1**: MG24, MG26, PG26

### LCD

**Versions by family:**

- **s0v1**: GG
- **s2v3**: MG26, PG26

### LCDRF

**Versions by family:**

- **s2v0**: MG26, PG26

### LDMA

**Versions by family:**

- **s2v0**: MG22, MG24, MG26, PG26
- **s2v1**: FG25

### LDMAXBAR

**Versions by family:**

- **s2v1**: MG22
- **s2v3**: MG24
- **s2v4**: FG25
- **s2v7**: MG26, PG26

### LESENSE

**Versions by family:**

- **s0v1**: GG
- **s2v1**: FG25

### LETIMER

**Versions by family:**

- **s0v1**: GG
- **s2v0**: MG22
- **s2v1**: FG25, MG24, MG26, PG26

### LEUART

**Versions by family:**

- **s0v1**: GG

### LFRCO

**Versions by family:**

- **s2v0**: FG25
- **s2v2**: MG24, MG26, PG26
- **s2v3**: MG22

### LFXO

**Versions by family:**

- **s2v0**: MG22
- **s2v1**: FG25, MG24, MG26, PG26

### MPAHBRAM

**Versions by family:**

- **s2v2**: FG25

### MSC

**Versions by family:**

- **s0v1**: GG
- **s2v3**: MG24
- **s2v4**: FG25
- **s2v8**: MG22
- **s2v9**: MG26, PG26

### MVP

**Versions by family:**

- **s2v1**: MG24
- **s2v2**: MG26, PG26

### PCNT

**Versions by family:**

- **s0v1**: GG
- **s2v1**: FG25, MG24, MG26, PG26

### PDM

**Versions by family:**

- **s2v0**: MG22

### PFMXPPRF

**Versions by family:**

- **s2v0**: FG25

### PRORTC

**Versions by family:**

- **s2v1**: MG22

### PRS

**Versions by family:**

- **s0v1**: GG
- **s2v1**: MG22
- **s2v3**: MG24
- **s2v4**: FG25
- **s2v6**: MG26, PG26

### RADIOAES

**Versions by family:**

- **s2v1**: FG25, MG22, MG24, MG26

### RFFPLL

**Versions by family:**

- **s2v1**: FG25

### RMU

**Versions by family:**

- **s0v1**: GG

### ROMTABLE

**Versions by family:**

- **s0v1**: GG

### RTC

**Versions by family:**

- **s0v1**: GG

### RTCC

**Versions by family:**

- **s2v1**: MG22

### SCRATCHPAD

**Versions by family:**

- **s2v0**: FG25, MG24

### SEMAILBOX_NS_HOST

**Versions by family:**

- **s2v1**: FG25, MG24, MG26, PG26

### SEMAILBOX_S_HOST

**Versions by family:**

- **s2v1**: FG25, MG24, MG26, PG26

### SMU

**Versions by family:**

- **s2v1**: MG22
- **s2v3**: MG24
- **s2v4**: FG25
- **s2v7**: MG26, PG26

### SMU_NS_CFGNS

**Versions by family:**

- **s2v1**: MG22
- **s2v3**: MG24
- **s2v4**: FG25
- **s2v7**: MG26, PG26

### SMU_S_CFGNS

**Versions by family:**

- **s2v1**: MG22
- **s2v3**: MG24
- **s2v4**: FG25
- **s2v7**: MG26, PG26

### SYSCFG

**Versions by family:**

- **s2v3**: MG24
- **s2v4**: FG25
- **s2v8**: MG22
- **s2v9**: MG26, PG26

### SYSCFG_NS_CFGNS

**Versions by family:**

- **s2v3**: MG24
- **s2v4**: FG25
- **s2v8**: MG22
- **s2v9**: MG26, PG26

### SYSCFG_S_CFGNS

**Versions by family:**

- **s2v3**: MG24
- **s2v4**: FG25
- **s2v8**: MG22
- **s2v9**: MG26, PG26

### SYSRTC

**Versions by family:**

- **s2v1**: FG25, MG24, MG26, PG26

### TIMER

**Versions by family:**

- **s0v1**: GG
- **s2v0**: MG22
- **s2v1**: FG25, MG24, MG26, PG26

### ULFRCO

**Versions by family:**

- **s2v0**: MG22
- **s2v1**: FG25, MG24, MG26, PG26

### USART

**Versions by family:**

- **s0v1**: GG
- **s2v0**: MG22, MG24, MG26, PG26

### USB

**Versions by family:**

- **s0v1**: GG

### USBAHB_NS_AHBS

**Versions by family:**

- **s2v1**: FG25

### USBAHB_S_AHBS

**Versions by family:**

- **s2v1**: FG25

### USBPLL

**Versions by family:**

- **s2v1**: FG25

### USB_NS_APBS

**Versions by family:**

- **s2v1**: FG25

### USB_S_APBS

**Versions by family:**

- **s2v1**: FG25

### USERDATA

**Versions by family:**

- **s2v1**: FG25, MG22, MG24, MG26, PG26

### VCMP

**Versions by family:**

- **s0v1**: GG

### VDAC

**Versions by family:**

- **s2v2**: FG25, MG24, MG26, PG26

### WDOG

**Versions by family:**

- **s0v1**: GG
- **s2v0**: MG22
- **s2v1**: FG25, MG24, MG26, PG26

