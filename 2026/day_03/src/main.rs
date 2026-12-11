use std::{ cmp, vec};

fn main() {
    let input = std::env::args().last().expect("");
    let lines = input.split("\n");
    let mut grid: Vec<Vec<char>> = vec![];

    for line in lines{
        grid.push(line.chars().collect());
    }

    let mut part_1 = 0;
    for i in 0..grid.len(){
        for j in 0..grid[i].len(){
            if grid[i][j] == '.' { continue; }
            // println!("starting count at {}:{} -> {}", i,j,grid[i][j]);
            let squares = count_squares(i, j, &grid);
            // println!("{}", squares);
            part_1 += squares;
        } 
    }
    
    let mut part_2 = 0;
    for i in 0..grid.len(){
        for j in 0..grid[i].len(){
            if grid[i][j] == '.'{ continue; }
            for k in i..grid.len(){
                for l in if k == i { j + 1 } else { 0 }..grid[k].len(){
                    if grid[k][l] == '.'{ continue; }
                    if k == i && l == j { continue; }
                    // println!("evaluating pair ({},{}) <-> ({},{})", i,j,k,l);

                    // let's do the math now
                    
                    let (x1, y1, x2, y2) = (i as i32, j as i32, k as i32, l as i32);
                    let doubled_x3 = y1-y2+x1+x2;
                    let doubled_y3 = x2-x1+y1+y2;
                    let doubled_x4 = y2-y1+x1+x2;
                    let doubled_y4 = x1-x2+y1+y2;
                    
                    if !is_even((doubled_x3,doubled_y3)) && !is_even((doubled_x4,doubled_y4)){ 
                        // println!("({},{}) -- ({},{})", doubled_x3, doubled_y3, doubled_x4, doubled_y4);
                        // println!("not valid vertices because some component is not even\n");
                        continue; 
                    }


                    let (x3,y3) = (doubled_x3/2, doubled_y3/2);
                    let (x4,y4) = (doubled_x4/2, doubled_y4/2);
                    
                    if !is_in_grid(&vec![(x3 as usize, y3 as usize),(x4 as usize, y4 as usize)], &grid){
                        // println!("({},{}) -- ({},{})", x3,y3,x4,y4);
                        // println!("out of bounds\n");
                        continue;
                    }

                    if !is_tree(&vec![(x3 as usize, y3 as usize),(x4 as usize, y4 as usize)], &grid){
                        // println!("({},{}) -- ({},{})", x3,y3,x4,y4);
                        // println!("no trees at some of this coordinates\n");
                        continue;
                    }

                    // println!("{},{}",x3,y3);
                    // println!("{},{}",x4,y4);
                    // println!("this vertices were valid!\n");
                    part_2 += 1;

                }
            }
        }
    }
    
    part_2 /= 2;
    println!("{}", part_1);
    println!("{}", part_2);

}

fn count_squares(x:usize, y: usize, grid:&Vec<Vec<char>>) -> i32{
    let mut squares = 0;
    let n = grid.len();
    let top = cmp::min(n - x, n - y);
    for k in 1..top{
        let vertices = vec![(x+k,y+k),(x+k,y),(x,y+k)];
        if !is_in_grid(&vertices, &grid) { continue }
            // println!("diagonal -> {}:{}", x + k, y + k);
        if !is_tree(&vertices, grid) { continue }
        squares += 1
    }
    squares
}

fn is_in_grid(vertices: &Vec<(usize,usize)>, grid:&Vec<Vec<char>>) -> bool{
   for vertex in vertices{
        if !(0 as usize <= vertex.0 && vertex. 0 < grid.len() && 0 as usize <= vertex.1 && vertex.1 < grid[vertex.0].len()){
            return  false;
        }
   }
   true
}

fn is_tree(vertices: &Vec<(usize,usize)>, grid:&Vec<Vec<char>>) -> bool{
    for vertex in vertices{
        // println!("analyzing {}:{}", vertex.0, vertex.1);
        // println!("checking if there is a tree at {}:{}", vertex.0, vertex.1);
        if grid[vertex.0][vertex.1] != '#' {
            return false;
        }
    }
    true
}

fn is_even(p:(i32,i32)) -> bool{
    return p.0 % 2 == 0 && p.1 % 2 == 0;
}