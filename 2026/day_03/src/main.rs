use std::cmp;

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
            println!("starting count at {}:{} -> {}", i,j,grid[i][j]);
            let squares = count_squares(i, j, &grid);
            // println!("{}", squares);
            part_1 += squares;
       } 
    }

    let mut part_2 = 0;
    

    println!("{}", part_1);
    println!("{}", part_2);

}

fn count_squares(x:usize, y: usize, grid:&Vec<Vec<char>>) -> i32{
    let mut squares = 0;
    let n = grid.len();
    let top = cmp::min(n - x, n - y);
    for k in 1..top{
        let vertices = vec![(x+k,y+k),(x+k,y),(x,y+k)];
        if is_in_grid(&vertices, &grid){
            // println!("diagonal -> {}:{}", x + k, y + k);
            squares += is_square(&vertices, &grid)
        }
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

fn is_square(vertices: &Vec<(usize,usize)>, grid:&Vec<Vec<char>>) -> i32{
    for vertex in vertices{
        // println!("analyzing {}:{}", vertex.0, vertex.1);
        if grid[vertex.0][vertex.1] != '#' {
            return 0;
        }
    }
    1
}