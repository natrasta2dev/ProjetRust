use rand::Rng;

/// Function that rolls 3 dice and returns the score obtained according to the 421 game rules
/// 
/// Scoring rules:
/// 1. 421 = 10 points
/// 2. 3 aces = 7 points
/// 3. 2 aces + 6 = 6 points
/// 4. 3 sixes = 6 points
/// 5. 2 aces + 5 = 5 points
/// 6. 3 x 5 = 5 points
/// 7. 2 aces + 4 = 4 points
/// 8. 3 x 4 = 4 points
/// 9. 2 aces + 3 = 3 points
/// 10. 3 x 3 = 3 points
/// 11. 2 aces + 2 = 2 points
/// 12. 3 x 2 = 2 points
/// 13. 3 + 2 + ace = 1 point
/// 14. Other combinations = 1 point
fn play() -> u32 {
    let mut rng = rand::thread_rng();
    
    // Roll 3 dice (values between 1 and 6)
    let die1 = rng.gen_range(1..=6);
    let die2 = rng.gen_range(1..=6);
    let die3 = rng.gen_range(1..=6);
    
    println!("  Roll: {} {} {}", die1, die2, die3);
    
    // Create a vector and sort it to facilitate checking
    let mut dice = vec![die1, die2, die3];
    dice.sort();
    
    // Check combinations in priority order
    
    // 1. 421 = 10 points
    if dice == vec![1, 2, 4] {
        return 10;
    }
    
    // 2. 3 aces = 7 points
    if dice == vec![1, 1, 1] {
        return 7;
    }
    
    // 3. 2 aces + 6 = 6 points
    if dice == vec![1, 1, 6] {
        return 6;
    }
    
    // 4. 3 sixes = 6 points
    if dice == vec![6, 6, 6] {
        return 6;
    }
    
    // 5. 2 aces + 5 = 5 points
    if dice == vec![1, 1, 5] {
        return 5;
    }
    
    // 6. 3 x 5 = 5 points
    if dice == vec![5, 5, 5] {
        return 5;
    }
    
    // 7. 2 aces + 4 = 4 points
    if dice == vec![1, 1, 4] {
        return 4;
    }
    
    // 8. 3 x 4 = 4 points
    if dice == vec![4, 4, 4] {
        return 4;
    }
    
    // 9. 2 aces + 3 = 3 points
    if dice == vec![1, 1, 3] {
        return 3;
    }
    
    // 10. 3 x 3 = 3 points
    if dice == vec![3, 3, 3] {
        return 3;
    }
    
    // 11. 2 aces + 2 = 2 points
    if dice == vec![1, 1, 2] {
        return 2;
    }
    
    // 12. 3 x 2 = 2 points
    if dice == vec![2, 2, 2] {
        return 2;
    }
    
    // 13. 3 + 2 + ace = 1 point
    if dice == vec![1, 2, 3] {
        return 1;
    }
    
    // 14. Other combinations = 1 point
    1
}

/// Simulates a game between two players
/// The first to reach 21 wins.
/// If both players exceed 21 in the same round, the one with the highest score wins.
fn main() {
    println!("=== 421 Game Simulation ===\n");
    
    let mut player1_score = 0;
    let mut player2_score = 0;
    let mut round = 1;
    
    loop {
        println!("--- Round {} ---", round);
        
        // Player 1's turn
        println!("Player 1 plays:");
        let points1 = play();
        player1_score += points1;
        println!("  Score: {} (Total: {})", points1, player1_score);
        
        // Check if player 1 won
        if player1_score >= 21 {
            println!("\n🎉 Player 1 won with {} points!", player1_score);
            break;
        }
        
        // Player 2's turn
        println!("\nPlayer 2 plays:");
        let points2 = play();
        player2_score += points2;
        println!("  Score: {} (Total: {})", points2, player2_score);
        
        // Check if player 2 won
        if player2_score >= 21 {
            // If both exceeded 21, the one with the highest score wins
            if player1_score > 21 && player2_score > 21 {
                if player1_score > player2_score {
                    println!("\n🎉 Player 1 won with {} points (Player 2: {} points)!", 
                             player1_score, player2_score);
                } else {
                    println!("\n🎉 Player 2 won with {} points (Player 1: {} points)!", 
                             player2_score, player1_score);
                }
            } else {
                println!("\n🎉 Player 2 won with {} points!", player2_score);
            }
            break;
        }
        
        // If both exceeded 21 in the same round
        if player1_score > 21 && player2_score > 21 {
            if player1_score > player2_score {
                println!("\n🎉 Player 1 won with {} points (Player 2: {} points)!", 
                         player1_score, player2_score);
            } else {
                println!("\n🎉 Player 2 won with {} points (Player 1: {} points)!", 
                         player2_score, player1_score);
            }
            break;
        }
        
        println!();
        round += 1;
    }
}
