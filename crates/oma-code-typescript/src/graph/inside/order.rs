//! How the compiler goes through the files of a project.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use rustc_hash::FxHashMap as HashMap;

use super::Home;

/// So many numbers are kept in the orders of all projects together. In a large repository the orders of all projects would
/// take more memory than a question has, and it costs little to make one again.
const MOST_NUMBERS: usize = 1 << 23;

/// How the compiler goes through the projects about which somebody has asked last.
#[derive(Default)]
pub struct Orders {
    /// With each comes when that was, by the number of the question.
    known: HashMap<Home, (Rc<Order>, u64)>,
    asked: u64,
    /// So many numbers the known ones have.
    size: usize,
    /// So many times somebody has gone through a project with only its own files.
    pub alone: usize,
}

impl Orders {
    pub fn get(&mut self, project: &Home) -> Option<Rc<Order>> {
        self.asked += 1;
        let (order, asked) = self.known.get_mut(project)?;
        *asked = self.asked;
        Some(order.clone())
    }

    /// Adds the order of a project that is not known.
    pub fn add(&mut self, project: Home, order: Rc<Order>) {
        self.size += order.size();
        // The one asked for last is still in use.
        while self.size > MOST_NUMBERS && self.known.len() > 1 {
            let oldest = self.known.iter().min_by_key(|(_, (_, asked))| *asked);
            let Some(oldest) = oldest.map(|(project, _)| project.clone()) else {
                break;
            };
            let gone = self.known.remove(&oldest);
            self.size -= gone.map_or(0, |(order, _)| order.size());
        }
        self.alone += usize::from(project.1);
        self.known.insert(project, (order, self.asked));
    }

    pub fn has(&self, project: &Home) -> bool {
        self.known.contains_key(project)
    }
}

/// The files whose imports the compiler follows by other configs than that of the project, by these.
pub type Guests = BTreeMap<Rc<str>, BTreeSet<usize>>;

/// How the compiler goes through the files of a project. It comes to a file, goes on to all that this one imports,
/// and takes the file itself only then. Where it has been already, it does not go again.
///
/// A large repository has a hundred thousand files and a thousand projects, and most projects have few of the files. So only
/// one list is as long as that of all files.
#[derive(Debug, Default)]
pub struct Order {
    /// For each file one more than the number of its stop, or 0 when the project does not have it.
    numbers: Vec<u32>,
    /// The files to which it comes, one after the other.
    stops: Vec<Stop>,
    /// The files to which the imports of these lead, those of one stop together.
    next: Vec<u32>,
    /// So many files it has taken.
    taken: u32,
    /// So many of the first ones are certain. The others are there because nobody can say what an import means. Nothing
    /// when there are none of these.
    certain: Option<u32>,
    pub guests: Guests,
    /// The import that it adds to files with tags.
    pub runtime: Option<String>,
}

/// One file on this way.
#[derive(Debug, Clone, Copy)]
struct Stop {
    file: u32,
    /// So many files it has taken before this one.
    taken: u32,
    /// The stop from which it comes to this one. One where it begins has its own number.
    from: u32,
    /// Where in [`Order::next`] its imports begin, and how many there are.
    next: u32,
    count: u32,
}

/// A repository with more files than this does not fit into the memory.
fn small(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

impl Order {
    /// One that has come to none of so many files yet.
    pub fn new(files: usize, runtime: Option<String>) -> Self {
        Self {
            numbers: vec![0; files],
            runtime,
            ..Self::default()
        }
    }

    /// How many numbers does it have?
    fn size(&self) -> usize {
        self.numbers.len() + 5 * self.stops.len() + self.next.len()
    }

    /// The number of the stop at a file: so many it has come to before this one.
    pub fn met(&self, file: usize) -> Option<usize> {
        (self.numbers[file] as usize).checked_sub(1)
    }

    /// So many files it has taken before this one.
    pub fn taken(&self, file: usize) -> Option<u32> {
        Some(self.stops[self.met(file)?].taken)
    }

    pub fn has(&self, file: usize) -> bool {
        self.numbers[file] > 0
    }

    pub fn surely_has(&self, file: usize) -> bool {
        self.met(file).is_some_and(|stop| self.is_certain(stop))
    }

    pub fn is_certain(&self, stop: usize) -> bool {
        let is_certain = |certain| stop < certain as usize;
        self.certain.is_none_or(is_certain)
    }

    /// The files to which it comes, one after the other, each with the number of its stop.
    pub fn files(&self) -> impl Iterator<Item = (usize, usize)> {
        let files = self.stops.iter().map(|stop| stop.file as usize);
        files.enumerate()
    }

    fn next(&self, stop: usize) -> impl Iterator<Item = usize> {
        let Stop { next, count, .. } = self.stops[stop];
        let next = &self.next[next as usize..][..count as usize];
        next.iter().map(|file| *file as usize)
    }

    /// It comes to a file from an import in another one, or begins with it.
    pub fn meet(&mut self, file: usize, from: Option<usize>) {
        let own = small(self.stops.len());
        let from = from.and_then(|from| self.met(from));
        self.stops.push(Stop {
            file: small(file),
            taken: 0,
            from: from.map_or(own, small),
            next: 0,
            count: 0,
        });
        self.numbers[file] = own + 1;
    }

    /// It is back at a file to which it has come, and has been where the imports of this one lead.
    pub fn take(&mut self, file: usize, next: impl Iterator<Item = usize>) {
        let Some(number) = self.met(file) else {
            return;
        };
        let begin = self.next.len();
        self.next.extend(next.map(small));
        let stop = &mut self.stops[number];
        (stop.next, stop.count) = (small(begin), small(self.next.len() - begin));
        stop.taken = self.taken;
        self.taken += 1;
    }

    /// From here on no file is certain.
    pub fn doubt(&mut self) {
        let certain = small(self.stops.len());
        self.certain.get_or_insert(certain);
    }

    /// Who reaches any of these files, through any number of imports, including cycles? By the numbers of the files.
    pub fn leading(&self, files: &[usize]) -> Vec<bool> {
        let mut before = vec![Vec::new(); self.numbers.len()];
        for (stop, file) in self.files() {
            for next in self.next(stop) {
                before[next].push(file);
            }
        }
        let mut leads = vec![false; self.numbers.len()];
        let mut queue = files.to_vec();
        while let Some(file) = queue.pop() {
            if !std::mem::replace(&mut leads[file], true) {
                queue.extend(&before[file]);
            }
        }
        leads
    }

    /// Does the compiler come to a stop when it begins with these files of the project?
    pub fn behind(&self, files: &[usize]) -> Vec<bool> {
        let mut is_needed = vec![false; self.stops.len()];
        let mut queue: Vec<_> = files.iter().filter_map(|file| self.met(*file)).collect();
        while let Some(stop) = queue.pop() {
            if !std::mem::replace(&mut is_needed[stop], true) {
                queue.extend(self.next(stop).filter_map(|file| self.met(file)));
            }
        }
        is_needed
    }

    /// Does the compiler go from these files as it does in another project: to the same ones, by the same configs, and so that
    /// it takes them in the same order?
    pub fn goes_like(&self, other: &Self, files: &[usize]) -> bool {
        let is_needed = self.behind(files);
        let mut taken = Vec::new();
        for (stop, file) in self.files().filter(|(stop, _)| is_needed[*stop]) {
            let there = other.met(file).filter(|there| {
                let is_certain = other.is_certain(*there) == self.is_certain(stop);
                is_certain && self.next(stop).eq(other.next(*there))
            });
            let Some(there) = there else {
                return false;
            };
            taken.push((self.stops[stop].taken, other.stops[there].taken));
        }
        taken.sort_unstable();
        let mut files = files.iter();
        files.all(|file| self.has(*file) == other.has(*file))
            && self.guests == other.guests
            && taken.is_sorted_by_key(|(_, there)| *there)
    }

    /// Where the compiler has to begin to read these files, and all that they import, in the same order as in the
    /// whole project.
    ///
    /// To some of them it comes there from a file that is not needed here. So it has to begin with each of these, at
    /// its turn. From there on it goes the same way, because whatever it leaves out here is imported by nothing that is
    /// needed.
    pub fn starts(&self, files: &[usize]) -> Vec<usize> {
        let is_needed = self.behind(files);
        let mut begins = vec![false; self.stops.len()];
        for stop in files.iter().filter_map(|file| self.met(*file)) {
            begins[stop] = true;
        }
        let comes_from = |stop: usize| {
            let from = self.stops[stop].from as usize;
            from != stop && is_needed[from]
        };
        let starts = self.files().filter(|(stop, _)| {
            let is_start = begins[*stop] || !comes_from(*stop);
            is_needed[*stop] && is_start
        });
        starts.map(|(_, file)| file).collect()
    }

    /// Where the imports of a file lead.
    #[cfg(test)]
    pub fn leads(&self, file: usize) -> Option<Vec<usize>> {
        Some(self.next(self.met(file)?).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Goes from file to file: `imports` says for each where its imports lead.
    fn order(imports: &[&[usize]], begins: &[usize]) -> Order {
        fn go(order: &mut Order, imports: &[&[usize]], file: usize) {
            for next in imports[file] {
                if !order.has(*next) {
                    order.meet(*next, Some(file));
                    go(order, imports, *next);
                }
            }
            order.take(file, imports[file].iter().copied());
        }
        let mut order = Order::new(imports.len(), None);
        for begin in begins {
            if !order.has(*begin) {
                order.meet(*begin, None);
                go(&mut order, imports, *begin);
            }
        }
        order
    }

    #[test]
    fn a_way_through_files() {
        // The second one is in no project, and two import each other.
        let order = order(&[&[2, 3], &[0], &[4], &[0], &[]], &[3, 4]);
        let met = |file| order.met(file);
        assert_eq!(
            [3, 0, 2, 4, 1].map(met),
            [Some(0), Some(1), Some(2), Some(3), None]
        );
        let taken = |file| order.taken(file);
        assert_eq!(
            [4, 2, 0, 3, 1].map(taken),
            [Some(0), Some(1), Some(2), Some(3), None]
        );
        assert_eq!(order.leads(0), Some(vec![2, 3]));
        assert_eq!(order.leads(1), None);
        assert_eq!(order.behind(&[2]), [false, false, true, true]);
        // To the last one it comes from the third one, but somebody asks for both.
        assert_eq!(order.starts(&[2]), [2]);
        assert_eq!(order.starts(&[4, 2]), [2, 4]);
        assert_eq!(order.starts(&[0]), [3, 0]);
        assert_eq!(order.leading(&[4]), [true, false, true, true, true]);
    }

    /// Two projects can have the same files and begin with others. Then the compiler goes the same way only behind some of them.
    #[test]
    fn the_same_way_in_two_projects() {
        let imports: [&[usize]; 6] = [&[1, 2], &[3], &[3], &[], &[2, 1], &[]];
        let one = order(&imports, &[0, 4]);
        let turned = order(&imports, &[4, 0]);
        let small = order(&imports, &[1]);
        let mut led = imports;
        led[2] = &[];
        let led = order(&led, &[0, 4]);
        let mut unsure = order(&imports, &[0]);
        unsure.doubt();
        unsure.meet(4, None);
        unsure.take(4, [2, 1].into_iter());
        let mut guided = order(&imports, &[0, 4]);
        guided.guests.insert("kit.json".into(), BTreeSet::from([4]));
        for (other, files, expected) in [
            (&turned, &[1][..], true),
            (&turned, &[2], true),
            // To these two it comes in another order.
            (&turned, &[1, 2], false),
            (&turned, &[0], false),
            // Neither has the last one.
            (&turned, &[5, 1], true),
            (&small, &[1], true),
            (&small, &[2], false),
            (&small, &[1, 2], false),
            // An import leads elsewhere.
            (&led, &[1], true),
            (&led, &[2], false),
            (&unsure, &[0], true),
            (&unsure, &[4], false),
            // Another config explains the imports of a file.
            (&guided, &[1], false),
        ] {
            assert_eq!(one.goes_like(other, files), expected, "{other:?} {files:?}");
            assert_eq!(
                other.goes_like(&one, files),
                expected,
                "{other:?} {files:?}"
            );
        }
    }

    /// Those that nobody has asked for the longest time go first, and never the last one.
    #[test]
    fn only_some_orders_are_kept() {
        let project = |number: usize| (Some(number.to_string()), true);
        let mut orders = Orders::default();
        let mut ask = |number: usize, size: usize| {
            if orders.get(&project(number)).is_none() {
                orders.add(project(number), Rc::new(Order::new(size, None)));
            }
            let known = (0..5).filter(|number| orders.has(&project(*number)));
            (known.collect::<Vec<_>>(), orders.alone)
        };
        let quarter = MOST_NUMBERS / 4;
        for number in 0..3 {
            ask(number, quarter);
        }
        assert_eq!(ask(3, quarter), (vec![0, 1, 2, 3], 4));
        assert_eq!(ask(0, quarter), (vec![0, 1, 2, 3], 4));
        assert_eq!(ask(4, quarter), (vec![0, 2, 3, 4], 5));
        assert_eq!(ask(1, 2 * MOST_NUMBERS), (vec![1, 4], 6));
        assert_eq!(ask(2, quarter), (vec![1, 2], 7));
    }
}
