fn main() {

    let mut inventory: Vec<Article> = Vec::new();

    loop {
        let mut searched_item = String::new();

        menu();
        let mut option = String::new();
        std::io::stdin().read_line(&mut option).expect("Failed to read line");
        let option = option.trim();

        match option {
            "1" => {
                let mut article_name = String::new();
                let mut article_price = String::new();
                let mut article_stock = String::new();

                println!("Ingresa el nombre del artículo: ");
                std::io::stdin().read_line(&mut article_name).expect("Error al ingresar el nombre");
                article_name = article_name.trim().parse().unwrap();

                println!("Ingresa el precio de cada artículo: ");
                std::io::stdin().read_line(&mut article_price).expect("Error al ingresar el precio");
                let article_price = article_price.trim().parse::<f64>();

                match article_price {
                    Err(_) => { println!("Stock inválido, intenta de nuevo"); continue; }
                    _ => {}
                }

                println!("Ingresa la cantidad de artículos: ");
                std::io::stdin().read_line(&mut article_stock).expect("Error al ingresar la cantidad");
                let article_stock = article_stock.trim().parse::<u32>();

                match article_stock {
                    Err(_) => { println!("Stock inválido, intenta de nuevo"); continue; }
                    _ => {}
                }

                let article = Article::new(article_name, article_price.unwrap(), article_stock.unwrap());
                println!("Se añadió el artículo '{}' con éxito", article.name);

                add_article(&mut inventory, article)
            },
            "2" => {
                show_inventory(&inventory);
            },
            "3" => {
                println!("Ingresa el nombre del artículo que deseas comprar: ");
                std::io::stdin().read_line(&mut searched_item).expect("Failed to read line");
                let searched_item = searched_item.trim().parse().unwrap();
                sell_article(&mut inventory, searched_item)
            },
            "4" => {
                println!("...saliendo del inventario");
                println!("La salida se completo con éxito");
                break;
            },
            _ => {
                println!("Algo sucedió, por favor, intenta de nuevo");
                continue
            },
        }
    }
}

fn menu() {
    println!("\n--- MENÚ DEL INVENTARIO ---
    1. Agregar artículo
    2. Mostrar inventario
    3. Comprar atículo
    4. Salir
    Elige una opción: ");
}

fn add_article (i: &mut Vec<Article>, a: Article) {
    i.push(a)
}

fn show_inventory(i: &Vec<Article>) {
    if !i.is_empty() {
        for e in i {
            e.show_information()
        }
    } else {
        println!("El inventario está vacío.");
    }
}

fn sell_article(i: &mut Vec<Article>, e: String) {
    if !i.is_empty() {
        for a in i {

            if a.name == e && a.stock > 0 {
                println!("Cantidad disponible inicial: {}", a.stock);
                a.stock -= 1;
                println!("¡Venta exitosa!");
                println!("Cantidad disponible actual: {}", a.stock);
                break;
            } else {
                println!("Lo sentimos, el producto se encuentra agotado")
            }
        }
    } else {
        println!("No hay productos disponibles")
    }
}

struct Article {
    name: String,
    price: f64,
    stock: u32
}

impl Article {
    fn new(name: String, price: f64, stock: u32) -> Article {
        Article {
            name,
            price,
            stock,
        }
    }

    fn show_information (&self) {
        println!("Article: {} | Price: ${} | Stock: {}", self.name, self.price, self.stock);
    }
}