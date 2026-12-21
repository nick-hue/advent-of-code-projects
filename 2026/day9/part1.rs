use std::fs;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TraceType {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BotLeft,
    BotRight,
}

impl TraceType {
    pub fn from(symbol: char) -> TraceType {
        match symbol {
            '#' => TraceType::Obstruction,
            '.' => TraceType::Damaged,
            '|' => TraceType::Vertical,
            '-' => TraceType::Horizontal,
            'F' => TraceType::TopLeft,
            '7' => TraceType::TopRight,
            'L' => TraceType::BotLeft,
            'J' => TraceType::BotRight,

            _ => panic!("error bad symbol [{symbol}]"),
        }
    }

    pub fn get_cost(symbol: char) -> u32 {
        match symbol {
            '#' => 0,
            '.' => 0,
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,

            _ => panic!("error bad symbol [{symbol}]"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trace {
    trace_type: TraceType,
    x: usize,
    y: usize,
    cost: u32,
    symbol: char,
}

impl Trace {
    pub fn from(symbol: char, x: usize, y: usize) -> Trace {
        Trace {
            trace_type: TraceType::from(symbol),
            x,
            y,
            cost: TraceType::get_cost(symbol),
            symbol,
        }
    }
}

pub fn fill_corners(traces: &mut [Trace], width: usize, height: usize) {
    let corners = [
        (0, 0, 'F'),
        (width - 1, 0, '7'),
        (0, height - 1, 'L'),
        (width - 1, height - 1, 'J'),
    ];
    for (x, y, symbol) in corners {
        let t = &mut traces[y * width + x];
        if t.trace_type == TraceType::Damaged {
            *t = Trace::from(symbol, x, y);
        }
    }
}

pub fn handle_vertical(trace: &Trace, traces: &mut [Trace], width: usize, height: usize) {
    for y in trace.y + 1..height {
        let check_trace = traces[y * width + trace.x];

        if check_trace.trace_type == TraceType::TopLeft || check_trace.symbol == '#' {
            // F closes with L below it, 7 closes with J
            let end = if trace.trace_type == TraceType::TopRight {
                'J'
            } else {
                'L'
            };
            traces[(y - 1) * width + trace.x] = Trace::from(end, trace.x, y - 1);
            break; // stop at the first thing below
        }
    }
}
pub fn handle_horizontal(trace: &Trace, traces: &mut [Trace], width: usize, height: usize) {
    for x in trace.x + 1..width {
        let check_trace = traces[trace.y * width + x];

        if check_trace.trace_type == TraceType::TopLeft || check_trace.symbol == '#' {
            let end = if trace.trace_type == TraceType::TopRight {
                'J'
            } else {
                'L'
            };
            trac
            traces[trace.y * width + x - 1] = Trace::from('J', x - 1, trace.y);
            break; // stop at the first thing to the right
        }
    }
}

pub fn per_trace_sure(trace: &Trace, traces: &mut [Trace], width: usize, height: usize) {
    match trace.trace_type {
        TraceType::TopLeft => handle_vertical(trace, traces, width, height),
        TraceType::TopRight => handle_vertical(trace, traces, width, height),
        TraceType::BotLeft => handle_horizontal(trace, traces, width, height),
        TraceType::BotRight => handle_horizontal(trace, traces, width, height),
        _ => panic!("Should not be here, symbol {}", trace.symbol),
    }
}

pub fn fill_sures(traces: &mut [Trace], width: usize, height: usize) {
    // fill corners
    fill_corners(traces, width, height);
    println!("after corner fills");
    display_traces(traces, width);

    for i in 0..traces.len() {
        let trace = traces[i]; // copy, so the slice is free to borrow mutably
        if trace.symbol == '.' || trace.symbol == '#' {
            continue;
        }
        println!("checking {:?}", trace);
        per_trace_sure(&trace, traces, width, height);
    }
}

pub fn display_traces(traces: &[Trace], width: usize) {
    for row in traces.chunks(width) {
        println!("{}", row.iter().map(|t| t.symbol).collect::<String>());
    }
}

fn main() {
    let input = fs::read_to_string("input_small.txt").unwrap();
    // let input = fs::read_to_string("input.txt").unwrap();

    let height = input.lines().count();
    let width = input.lines().next().unwrap().len();

    let mut traces: Vec<Trace> = Vec::<Trace>::new();
    // get existing ones
    for (y, line) in input.lines().enumerate() {
        //for (x, item) in line.chars().enumerate().filter(|(_, c)| *c != '.') {
        for (x, item) in line.chars().enumerate() {
            traces.push(Trace::from(item, x, y));
        }
    }

    display_traces(&traces, width);
    fill_sures(&mut traces, width, height);
    println!("after all fills");
    display_traces(&traces, width);
}
