use std::hint::black_box;
use std::time::Instant;

const MAX_APPENDAGE_BYTES: usize = 1_024;
const ENTER_ORDER_BASE_LEN: usize = 47;
const ORDER_ACCEPTED_BASE_LEN: usize = 64;
const ORDER_REPLACED_BASE_LEN: usize = 68;
const ORDER_CANCELED_LEN: usize = 18;
const ORDER_EXECUTED_BASE_LEN: usize = 36;
const ORDER_REJECTED_LEN: usize = 29;
const TAG_MIN_QTY: u8 = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Buy,
    Sell,
    SellShort,
    SellShortExempt,
}

impl Side {
    fn to_byte(self) -> u8 {
        match self {
            Side::Buy => b'B',
            Side::Sell => b'S',
            Side::SellShort => b'T',
            Side::SellShortExempt => b'E',
        }
    }
    fn from_byte(b: u8) -> Result<Self, &'static str> {
        match b {
            b'B' => Ok(Side::Buy),
            b'S' => Ok(Side::Sell),
            b'T' => Ok(Side::SellShort),
            b'E' => Ok(Side::SellShortExempt),
            _ => Err("bad side"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TimeInForce {
    Day,
    ImmediateOrCancel,
    Gtx,
    Gtt,
    AfterHours,
}

impl TimeInForce {
    fn to_byte(self) -> u8 {
        match self {
            TimeInForce::Day => b'0',
            TimeInForce::ImmediateOrCancel => b'3',
            TimeInForce::Gtx => b'5',
            TimeInForce::Gtt => b'6',
            TimeInForce::AfterHours => b'E',
        }
    }
    fn from_byte(b: u8) -> Result<Self, &'static str> {
        match b {
            b'0' => Ok(TimeInForce::Day),
            b'3' => Ok(TimeInForce::ImmediateOrCancel),
            b'5' => Ok(TimeInForce::Gtx),
            b'6' => Ok(TimeInForce::Gtt),
            b'E' => Ok(TimeInForce::AfterHours),
            _ => Err("bad tif"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Display {
    Visible,
    Hidden,
    Attributable,
    Conformant,
}

impl Display {
    fn to_byte(self) -> u8 {
        match self {
            Display::Visible => b'Y',
            Display::Hidden => b'N',
            Display::Attributable => b'A',
            Display::Conformant => b'Z',
        }
    }
    fn from_byte(b: u8) -> Result<Self, &'static str> {
        match b {
            b'Y' => Ok(Display::Visible),
            b'N' => Ok(Display::Hidden),
            b'A' => Ok(Display::Attributable),
            b'Z' => Ok(Display::Conformant),
            _ => Err("bad display"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Capacity {
    Agency,
    Principal,
    RisklessPrincipal,
    Other,
}

impl Capacity {
    fn to_byte(self) -> u8 {
        match self {
            Capacity::Agency => b'A',
            Capacity::Principal => b'P',
            Capacity::RisklessPrincipal => b'R',
            Capacity::Other => b'O',
        }
    }
    fn from_byte(b: u8) -> Result<Self, &'static str> {
        match b {
            b'A' => Ok(Capacity::Agency),
            b'P' => Ok(Capacity::Principal),
            b'R' => Ok(Capacity::RisklessPrincipal),
            b'O' => Ok(Capacity::Other),
            _ => Err("bad capacity"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum IsoEligibility {
    Eligible,
    NotEligible,
}

impl IsoEligibility {
    fn to_byte(self) -> u8 {
        match self {
            IsoEligibility::Eligible => b'Y',
            IsoEligibility::NotEligible => b'N',
        }
    }
    fn from_byte(b: u8) -> Result<Self, &'static str> {
        match b {
            b'Y' => Ok(IsoEligibility::Eligible),
            b'N' => Ok(IsoEligibility::NotEligible),
            _ => Err("bad iso"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CrossType {
    Continuous,
    Opening,
    Closing,
    HaltIpo,
    Supplemental,
    Retail,
    ExtendedLife,
    AfterHoursClose,
}

impl CrossType {
    fn to_byte(self) -> u8 {
        match self {
            CrossType::Continuous => b'N',
            CrossType::Opening => b'O',
            CrossType::Closing => b'C',
            CrossType::HaltIpo => b'H',
            CrossType::Supplemental => b'S',
            CrossType::Retail => b'R',
            CrossType::ExtendedLife => b'E',
            CrossType::AfterHoursClose => b'A',
        }
    }
    fn from_byte(b: u8) -> Result<Self, &'static str> {
        match b {
            b'N' => Ok(CrossType::Continuous),
            b'O' => Ok(CrossType::Opening),
            b'C' => Ok(CrossType::Closing),
            b'H' => Ok(CrossType::HaltIpo),
            b'S' => Ok(CrossType::Supplemental),
            b'R' => Ok(CrossType::Retail),
            b'E' => Ok(CrossType::ExtendedLife),
            b'A' => Ok(CrossType::AfterHoursClose),
            _ => Err("bad cross"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OrderState {
    Live,
    Dead,
}

impl OrderState {
    fn to_byte(self) -> u8 {
        match self {
            OrderState::Live => b'L',
            OrderState::Dead => b'D',
        }
    }
    fn from_byte(b: u8) -> Result<Self, &'static str> {
        match b {
            b'L' => Ok(OrderState::Live),
            b'D' => Ok(OrderState::Dead),
            _ => Err("bad state"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CancelReason {
    UserRequested,
    ImmediateOrCancel,
    Timeout,
    Supervisory,
    RegulatoryRestriction,
    SelfMatchPrevention,
    SystemCancel,
    Closed,
    PostOnlyCancel,
    MaxOrderSize,
    MarketCollars,
    Halted,
    OpenProtection,
    RiskCancel,
    Other(u8),
}

impl CancelReason {
    fn to_byte(self) -> u8 {
        match self {
            CancelReason::UserRequested => b'U',
            CancelReason::ImmediateOrCancel => b'I',
            CancelReason::Timeout => b'T',
            CancelReason::Supervisory => b'S',
            CancelReason::RegulatoryRestriction => b'D',
            CancelReason::SelfMatchPrevention => b'Q',
            CancelReason::SystemCancel => b'Z',
            CancelReason::Closed => b'E',
            CancelReason::PostOnlyCancel => b'F',
            CancelReason::MaxOrderSize => b'G',
            CancelReason::MarketCollars => b'K',
            CancelReason::Halted => b'H',
            CancelReason::OpenProtection => b'X',
            CancelReason::RiskCancel => b'e',
            CancelReason::Other(b) => b,
        }
    }
    fn from_byte(b: u8) -> Result<Self, &'static str> {
        match b {
            b'U' => Ok(CancelReason::UserRequested),
            b'I' => Ok(CancelReason::ImmediateOrCancel),
            b'T' => Ok(CancelReason::Timeout),
            b'S' => Ok(CancelReason::Supervisory),
            b'D' => Ok(CancelReason::RegulatoryRestriction),
            b'Q' => Ok(CancelReason::SelfMatchPrevention),
            b'Z' => Ok(CancelReason::SystemCancel),
            b'E' => Ok(CancelReason::Closed),
            b'F' => Ok(CancelReason::PostOnlyCancel),
            b'G' => Ok(CancelReason::MaxOrderSize),
            b'K' => Ok(CancelReason::MarketCollars),
            b'H' => Ok(CancelReason::Halted),
            b'X' => Ok(CancelReason::OpenProtection),
            b'e' => Ok(CancelReason::RiskCancel),
            0x21..=0x7E => Ok(CancelReason::Other(b)),
            _ => Err("bad cancel reason"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LiquidityFlag {
    Added,
    Removed,
    NonDisplayedAdding,
    OpeningCross,
    OpeningImbalanceOnly,
    ClosingCross,
    ClosingImbalanceOnly,
    HaltIpoCross,
    HaltIpoImbalanceOnly,
    Other(u8),
}

impl LiquidityFlag {
    fn to_byte(self) -> u8 {
        match self {
            LiquidityFlag::Added => b'A',
            LiquidityFlag::Removed => b'R',
            LiquidityFlag::NonDisplayedAdding => b'J',
            LiquidityFlag::OpeningCross => b'O',
            LiquidityFlag::OpeningImbalanceOnly => b'M',
            LiquidityFlag::ClosingCross => b'C',
            LiquidityFlag::ClosingImbalanceOnly => b'L',
            LiquidityFlag::HaltIpoCross => b'H',
            LiquidityFlag::HaltIpoImbalanceOnly => b'K',
            LiquidityFlag::Other(b) => b,
        }
    }
    fn from_byte(b: u8) -> Result<Self, &'static str> {
        match b {
            b'A' => Ok(LiquidityFlag::Added),
            b'R' => Ok(LiquidityFlag::Removed),
            b'J' => Ok(LiquidityFlag::NonDisplayedAdding),
            b'O' => Ok(LiquidityFlag::OpeningCross),
            b'M' => Ok(LiquidityFlag::OpeningImbalanceOnly),
            b'C' => Ok(LiquidityFlag::ClosingCross),
            b'L' => Ok(LiquidityFlag::ClosingImbalanceOnly),
            b'H' => Ok(LiquidityFlag::HaltIpoCross),
            b'K' => Ok(LiquidityFlag::HaltIpoImbalanceOnly),
            0x20..=0x7E => Ok(LiquidityFlag::Other(b)),
            _ => Err("bad liq"),
        }
    }
}

#[allow(dead_code)]
struct EnterOrder {
    user_ref_num: u32,
    side: Side,
    quantity: u32,
    symbol: String,
    price: u64,
    time_in_force: TimeInForce,
    display: Display,
    capacity: Capacity,
    iso: IsoEligibility,
    cross_type: CrossType,
    cl_ord_id: String,
    appendages: Vec<u8>,
}

#[allow(dead_code)]
enum OutboundMessage {
    Accepted {
        timestamp_ns: u64,
        user_ref_num: u32,
        side: Side,
        quantity: u32,
        symbol: String,
        price: u64,
        time_in_force: TimeInForce,
        display: Display,
        order_ref_num: u64,
        capacity: Capacity,
        iso: IsoEligibility,
        cross_type: CrossType,
        order_state: OrderState,
        cl_ord_id: String,
        appendages: Vec<u8>,
    },
    Replaced {
        timestamp_ns: u64,
        orig_user_ref_num: u32,
        new_user_ref_num: u32,
        side: Side,
        quantity: u32,
        symbol: String,
        price: u64,
        time_in_force: TimeInForce,
        display: Display,
        order_ref_num: u64,
        capacity: Capacity,
        iso: IsoEligibility,
        cross_type: CrossType,
        order_state: OrderState,
        cl_ord_id: String,
        appendages: Vec<u8>,
    },
    Canceled {
        timestamp_ns: u64,
        user_ref_num: u32,
        decrement_shares: u32,
        reason: CancelReason,
        appendages: Vec<u8>,
    },
    Executed {
        timestamp_ns: u64,
        user_ref_num: u32,
        executed_shares: u32,
        execution_price: u64,
        liquidity_flag: LiquidityFlag,
        match_number: u64,
        appendages: Vec<u8>,
    },
    Rejected {
        timestamp_ns: u64,
        user_ref_num: u32,
        reason: u16,
        cl_ord_id: String,
        appendages: Vec<u8>,
    },
}

fn read_u16_be(d: &[u8], o: usize) -> u16 {
    u16::from_be_bytes([d[o], d[o + 1]])
}
fn read_u32_be(d: &[u8], o: usize) -> u32 {
    u32::from_be_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn read_u64_be(d: &[u8], o: usize) -> u64 {
    u64::from_be_bytes([
        d[o],
        d[o + 1],
        d[o + 2],
        d[o + 3],
        d[o + 4],
        d[o + 5],
        d[o + 6],
        d[o + 7],
    ])
}

fn push_ascii_padded(out: &mut Vec<u8>, s: &str, width: usize, allow_empty: bool) -> Result<(), &'static str> {
    let raw = s.as_bytes();
    if raw.len() > width {
        return Err("too long");
    }
    if !allow_empty && (raw.is_empty() || raw[0] == b' ') {
        return Err("empty/leading space");
    }
    if !raw.is_empty() && raw[raw.len() - 1] == b' ' {
        return Err("trailing space");
    }
    if raw.iter().any(|&c| c < 0x20 || c > 0x7E) {
        return Err("bad ascii");
    }
    out.extend_from_slice(raw);
    for _ in raw.len()..width {
        out.push(b' ');
    }
    Ok(())
}

fn read_ascii_padded(d: &[u8], off: usize, width: usize, allow_empty: bool) -> Result<String, &'static str> {
    let slice = &d[off..off + width];
    if slice.iter().any(|&c| c < 0x20 || c > 0x7E) {
        return Err("bad ascii");
    }
    let mut end = width;
    while end > 0 && slice[end - 1] == b' ' {
        end -= 1;
    }
    if !allow_empty && slice[0] == b' ' {
        return Err("empty/leading space");
    }
    Ok(std::str::from_utf8(&slice[..end]).map_err(|_| "utf8")?.to_owned())
}

fn read_appendages_tail(d: &[u8], base_len: usize) -> Result<Vec<u8>, &'static str> {
    if d.len() < base_len {
        return Err("truncated");
    }
    let app_len = read_u16_be(d, base_len - 2) as usize;
    if app_len > MAX_APPENDAGE_BYTES {
        return Err("app too large");
    }
    if d.len() != base_len + app_len {
        return Err("len mismatch");
    }
    Ok(d[base_len..base_len + app_len].to_vec())
}

fn read_optional_appendages_tail(d: &[u8], base_len: usize) -> Result<Vec<u8>, &'static str> {
    if d.len() < base_len {
        return Err("truncated");
    }
    if d.len() == base_len {
        return Ok(Vec::new());
    }
    if d.len() < base_len + 2 {
        return Err("truncated");
    }
    let app_len = read_u16_be(d, base_len) as usize;
    if app_len > MAX_APPENDAGE_BYTES {
        return Err("app too large");
    }
    if d.len() != base_len + 2 + app_len {
        return Err("len mismatch");
    }
    Ok(d[base_len + 2..base_len + 2 + app_len].to_vec())
}

fn encode_enter_order(m: &EnterOrder) -> Result<Vec<u8>, &'static str> {
    if m.display == Display::Conformant {
        return Err("outbound-only display");
    }
    if m.appendages.len() > MAX_APPENDAGE_BYTES {
        return Err("app too large");
    }
    let mut out = Vec::with_capacity(ENTER_ORDER_BASE_LEN + m.appendages.len());
    out.push(b'O');
    out.extend_from_slice(&m.user_ref_num.to_be_bytes());
    out.push(m.side.to_byte());
    out.extend_from_slice(&m.quantity.to_be_bytes());
    push_ascii_padded(&mut out, &m.symbol, 8, false)?;
    out.extend_from_slice(&m.price.to_be_bytes());
    out.push(m.time_in_force.to_byte());
    out.push(m.display.to_byte());
    out.push(m.capacity.to_byte());
    out.push(m.iso.to_byte());
    out.push(m.cross_type.to_byte());
    push_ascii_padded(&mut out, &m.cl_ord_id, 14, true)?;
    out.extend_from_slice(&(m.appendages.len() as u16).to_be_bytes());
    out.extend_from_slice(&m.appendages);
    Ok(out)
}

fn parse_enter_order(d: &[u8]) -> Result<EnterOrder, &'static str> {
    if d.is_empty() || d[0] != b'O' {
        return Err("bad type");
    }
    let appendages = read_appendages_tail(d, ENTER_ORDER_BASE_LEN)?;
    let display = Display::from_byte(d[27])?;
    if display == Display::Conformant {
        return Err("outbound-only display");
    }
    Ok(EnterOrder {
        user_ref_num: read_u32_be(d, 1),
        side: Side::from_byte(d[5])?,
        quantity: read_u32_be(d, 6),
        symbol: read_ascii_padded(d, 10, 8, false)?,
        price: read_u64_be(d, 18),
        time_in_force: TimeInForce::from_byte(d[26])?,
        display,
        capacity: Capacity::from_byte(d[28])?,
        iso: IsoEligibility::from_byte(d[29])?,
        cross_type: CrossType::from_byte(d[30])?,
        cl_ord_id: read_ascii_padded(d, 31, 14, true)?,
        appendages,
    })
}

fn parse_outbound(d: &[u8]) -> Result<OutboundMessage, &'static str> {
    if d.is_empty() {
        return Err("empty");
    }
    match d[0] {
        b'A' => {
            let appendages = read_appendages_tail(d, ORDER_ACCEPTED_BASE_LEN)?;
            Ok(OutboundMessage::Accepted {
                timestamp_ns: read_u64_be(d, 1),
                user_ref_num: read_u32_be(d, 9),
                side: Side::from_byte(d[13])?,
                quantity: read_u32_be(d, 14),
                symbol: read_ascii_padded(d, 18, 8, false)?,
                price: read_u64_be(d, 26),
                time_in_force: TimeInForce::from_byte(d[34])?,
                display: Display::from_byte(d[35])?,
                order_ref_num: read_u64_be(d, 36),
                capacity: Capacity::from_byte(d[44])?,
                iso: IsoEligibility::from_byte(d[45])?,
                cross_type: CrossType::from_byte(d[46])?,
                order_state: OrderState::from_byte(d[47])?,
                cl_ord_id: read_ascii_padded(d, 48, 14, true)?,
                appendages,
            })
        }
        b'U' => {
            let appendages = read_appendages_tail(d, ORDER_REPLACED_BASE_LEN)?;
            Ok(OutboundMessage::Replaced {
                timestamp_ns: read_u64_be(d, 1),
                orig_user_ref_num: read_u32_be(d, 9),
                new_user_ref_num: read_u32_be(d, 13),
                side: Side::from_byte(d[17])?,
                quantity: read_u32_be(d, 18),
                symbol: read_ascii_padded(d, 22, 8, false)?,
                price: read_u64_be(d, 30),
                time_in_force: TimeInForce::from_byte(d[38])?,
                display: Display::from_byte(d[39])?,
                order_ref_num: read_u64_be(d, 40),
                capacity: Capacity::from_byte(d[48])?,
                iso: IsoEligibility::from_byte(d[49])?,
                cross_type: CrossType::from_byte(d[50])?,
                order_state: OrderState::from_byte(d[51])?,
                cl_ord_id: read_ascii_padded(d, 52, 14, true)?,
                appendages,
            })
        }
        b'C' => {
            let appendages = read_optional_appendages_tail(d, ORDER_CANCELED_LEN)?;
            Ok(OutboundMessage::Canceled {
                timestamp_ns: read_u64_be(d, 1),
                user_ref_num: read_u32_be(d, 9),
                decrement_shares: read_u32_be(d, 13),
                reason: CancelReason::from_byte(d[17])?,
                appendages,
            })
        }
        b'E' => {
            let appendages = read_appendages_tail(d, ORDER_EXECUTED_BASE_LEN)?;
            Ok(OutboundMessage::Executed {
                timestamp_ns: read_u64_be(d, 1),
                user_ref_num: read_u32_be(d, 9),
                executed_shares: read_u32_be(d, 13),
                execution_price: read_u64_be(d, 17),
                liquidity_flag: LiquidityFlag::from_byte(d[25])?,
                match_number: read_u64_be(d, 26),
                appendages,
            })
        }
        b'J' => {
            let appendages = read_optional_appendages_tail(d, ORDER_REJECTED_LEN)?;
            Ok(OutboundMessage::Rejected {
                timestamp_ns: read_u64_be(d, 1),
                user_ref_num: read_u32_be(d, 9),
                reason: read_u16_be(d, 13),
                cl_ord_id: read_ascii_padded(d, 15, 14, true)?,
                appendages,
            })
        }
        _ => Err("unknown"),
    }
}

fn bench_symbol(idx: u64) -> &'static str {
    match idx % 4 {
        0 => "AAPL",
        1 => "MSFT",
        2 => "NVDA",
        _ => "AMZN",
    }
}

fn bench_side(idx: u64) -> Side {
    match idx % 4 {
        0 => Side::Buy,
        1 => Side::Sell,
        2 => Side::SellShort,
        _ => Side::SellShortExempt,
    }
}

fn run_roundtrip_enter_order_100() -> u64 {
    let mut cs = 0u64;
    for idx in 0..100u64 {
        let app = if idx % 4 == 0 {
            vec![0x05u8, TAG_MIN_QTY, 0, 0, 0, 0x64]
        } else {
            Vec::new()
        };
        let msg = EnterOrder {
            user_ref_num: (1_000 + idx) as u32,
            side: bench_side(idx),
            quantity: (100 + idx * 10) as u32,
            symbol: bench_symbol(idx).to_owned(),
            price: 1_854_250 + idx * 25,
            time_in_force: TimeInForce::Day,
            display: Display::Visible,
            capacity: Capacity::Agency,
            iso: IsoEligibility::Eligible,
            cross_type: CrossType::Continuous,
            cl_ord_id: "ORD-2026-0001".to_owned(),
            appendages: app,
        };
        let wire = encode_enter_order(black_box(&msg)).unwrap();
        let dec = parse_enter_order(black_box(&wire)).unwrap();
        cs += dec.user_ref_num as u64 + dec.quantity as u64 + dec.price + dec.appendages.len() as u64;
    }
    cs
}

fn build_outbound_batch() -> Vec<Vec<u8>> {
    let mut batch = Vec::with_capacity(100);
    for idx in 0..100u64 {
        let ts = 34_200_000_000_000 + idx * 1_000;
        let mut out = Vec::new();
        match idx % 5 {
            0 => {
                out.push(b'A');
                out.extend_from_slice(&ts.to_be_bytes());
                out.extend_from_slice(&((2_000 + idx) as u32).to_be_bytes());
                out.push(bench_side(idx).to_byte());
                out.extend_from_slice(&((100 + idx * 5) as u32).to_be_bytes());
                push_ascii_padded(&mut out, bench_symbol(idx), 8, false).unwrap();
                out.extend_from_slice(&(1_854_250 + idx * 25).to_be_bytes());
                out.push(TimeInForce::Day.to_byte());
                out.push(Display::Visible.to_byte());
                out.extend_from_slice(&(900_000 + idx).to_be_bytes());
                out.push(Capacity::Agency.to_byte());
                out.push(IsoEligibility::Eligible.to_byte());
                out.push(CrossType::Continuous.to_byte());
                out.push(OrderState::Live.to_byte());
                push_ascii_padded(&mut out, "ORD-2026-0001", 14, true).unwrap();
                out.extend_from_slice(&0u16.to_be_bytes());
            }
            1 => {
                out.push(b'E');
                out.extend_from_slice(&ts.to_be_bytes());
                out.extend_from_slice(&((2_000 + idx) as u32).to_be_bytes());
                out.extend_from_slice(&((50 + idx) as u32).to_be_bytes());
                out.extend_from_slice(&(1_854_300 + idx * 10).to_be_bytes());
                out.push(LiquidityFlag::Added.to_byte());
                out.extend_from_slice(&(700_000 + idx).to_be_bytes());
                out.extend_from_slice(&0u16.to_be_bytes());
            }
            2 => {
                out.push(b'U');
                out.extend_from_slice(&ts.to_be_bytes());
                out.extend_from_slice(&((2_000 + idx) as u32).to_be_bytes());
                out.extend_from_slice(&((3_000 + idx) as u32).to_be_bytes());
                out.push(bench_side(idx).to_byte());
                out.extend_from_slice(&((200 + idx * 5) as u32).to_be_bytes());
                push_ascii_padded(&mut out, bench_symbol(idx), 8, false).unwrap();
                out.extend_from_slice(&(1_855_000 + idx * 25).to_be_bytes());
                out.push(TimeInForce::Day.to_byte());
                out.push(Display::Visible.to_byte());
                out.extend_from_slice(&(950_000 + idx).to_be_bytes());
                out.push(Capacity::Principal.to_byte());
                out.push(IsoEligibility::NotEligible.to_byte());
                out.push(CrossType::Continuous.to_byte());
                out.push(OrderState::Live.to_byte());
                push_ascii_padded(&mut out, "RPL-2026-0002", 14, true).unwrap();
                out.extend_from_slice(&0u16.to_be_bytes());
            }
            3 => {
                out.push(b'C');
                out.extend_from_slice(&ts.to_be_bytes());
                out.extend_from_slice(&((2_000 + idx) as u32).to_be_bytes());
                out.extend_from_slice(&((25 + idx) as u32).to_be_bytes());
                out.push(CancelReason::UserRequested.to_byte());
            }
            _ => {
                out.push(b'J');
                out.extend_from_slice(&ts.to_be_bytes());
                out.extend_from_slice(&((2_000 + idx) as u32).to_be_bytes());
                out.extend_from_slice(&((100 + idx) as u16).to_be_bytes());
                push_ascii_padded(&mut out, "REJ-2026-0003", 14, true).unwrap();
            }
        }
        batch.push(out);
    }
    batch
}

fn run_decode_outbound_100(batch: &[Vec<u8>]) -> u64 {
    let mut cs = 0u64;
    for wire in batch {
        match parse_outbound(black_box(wire)).unwrap() {
            OutboundMessage::Accepted { user_ref_num, quantity, price, order_ref_num, .. } => {
                cs += user_ref_num as u64 + quantity as u64 + price + order_ref_num;
            }
            OutboundMessage::Executed { user_ref_num, executed_shares, execution_price, match_number, .. } => {
                cs += user_ref_num as u64 + executed_shares as u64 + execution_price + match_number;
            }
            OutboundMessage::Replaced { orig_user_ref_num, new_user_ref_num, price, order_ref_num, .. } => {
                cs += orig_user_ref_num as u64 + new_user_ref_num as u64 + price + order_ref_num;
            }
            OutboundMessage::Canceled { user_ref_num, decrement_shares, .. } => {
                cs += user_ref_num as u64 + decrement_shares as u64;
            }
            OutboundMessage::Rejected { user_ref_num, reason, .. } => {
                cs += user_ref_num as u64 + reason as u64;
            }
        }
    }
    cs
}

fn bench<F: FnMut() -> u64>(name: &str, expected_cs: u64, iters: usize, mut f: F) {
    let cs = f();
    assert_eq!(cs, expected_cs, "checksum mismatch for {name}");
    for _ in 0..500 {
        black_box(f());
    }
    let samples = 10;
    let mut vals = Vec::with_capacity(samples);
    let mut acc = 0u64;
    for _ in 0..samples {
        let t0 = Instant::now();
        for _ in 0..iters {
            acc = acc.wrapping_add(f());
        }
        vals.push(t0.elapsed().as_nanos() as f64 / iters as f64);
    }
    black_box(acc);
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("{name}: median={:.1} ns/iter (checksum={expected_cs})", vals[samples / 2]);
}

fn main() {
    bench("rust_roundtrip_enter_order_100", 185_713_350, 20_000, run_roundtrip_enter_order_100);
    let batch = build_outbound_batch();
    bench("rust_decode_outbound_100", 162_611_310, 40_000, || run_decode_outbound_100(&batch));
}
