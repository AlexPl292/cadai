use cad_evals::{benchmark_jobs, Backend};
use std::{fs, path::Path};

#[test]
fn paired_inputs() {
    // T009 corpus and bench/README.md define the order and exact agent text.
    let root = Path::new("../bench/tasks");
    let jobs = benchmark_jobs(root).unwrap();
    assert_eq!(jobs.len(), 36);
    let order = fs::read_to_string(root.join("order.txt")).unwrap();
    for (name, pair) in order.lines().zip(jobs.as_chunks::<2>().0) {
        assert_eq!(pair[0].backend, Backend::Cadai);
        assert_eq!(pair[1].backend, Backend::Build123d);
        for job in pair {
            assert_eq!(job.task, name);
            assert_eq!(
                job.prompt,
                fs::read_to_string(root.join(name).join("prompt.md")).unwrap()
            );
        }
    }
}

#[test]
fn invalid_inputs() {
    let root = std::env::temp_dir().join(format!("cadai-jobs-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("part")).unwrap();
    let order = root.join("order.txt");
    fs::write(&order, "part").unwrap();
    for input in [None, Some(" \n")] {
        if let Some(text) = input {
            fs::write(root.join("part/prompt.md"), text).unwrap();
        }
        assert!(benchmark_jobs(&root)
            .unwrap_err()
            .contains("part/prompt.md"));
    }
    fs::write(root.join("part/prompt.md"), "box").unwrap();
    for text in ["", "part\npart", "../part", "/part", ".", "a/b", " "] {
        fs::write(&order, text).unwrap();
        assert!(benchmark_jobs(&root).unwrap_err().contains("order.txt"));
    }
    fs::remove_dir_all(root).unwrap();
}
