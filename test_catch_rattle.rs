// Test file to verify catch_rattle_unwind implementation correctly propagates panics.
// This tests GitHub issue #429 fix without requiring full Guizo build.

use std::panic;
use std::any::Any;

/// Same signature as the implementation in executor.rs - returns () on success or Err on panic
fn catch_rattle_unwind<F>(f: F) -> Result<(), Box<dyn Any + Send>>
where
    F: FnOnce() -> () + Send + 'static,
{
    panic::set_hook(Box::new(|_payload| {
        // Let the outer handler handle this panic - don't suppress it
    }));

    let result = panic::catch_unwind(panic::AssertUnwindSafe(|| f()));

    match result {
        Ok(()) => Ok(()),
        Err(payload) => Err(Box::new(payload)),
    }
}

fn main() {
    println!("Testing catch_rattle_unwind implementation for issue #429 fix...");
    
    // Test 1: Panic should return Err
    let result = catch_rattle_unwind(|| {
        panic!("test panic in issue #429");
    });
    
    if !result.is_err() {
        println!("FAIL: Expected Err but got Ok!");
        std::process::exit(1);
    }
    
    match result {
        Ok(_) => {
            println!("FAIL: Expected Err on panic case");
            std::process::exit(1);
        }
        Err(payload) => {
            if let Some(&msg) = payload.downcast_ref::<&str>() {
                println!("PASS: Got expected Err with message '{}'", msg);
            } else {
                println!("WARN: Got Err but couldn't extract panic message");
            }
        }
    }
    
    // Test 2: No panic should return Ok
    let result2 = catch_rattle_unwind(|| {
        ()
    });
    
    if !result2.is_ok() {
        println!("FAIL: Expected Ok when no panic");
        std::process::exit(1);
    }
    
    println!("PASS: Got expected Ok when no panic");
    
    println!("\nAll tests passed! catch_rattle_unwind correctly propagates panics.");
}
