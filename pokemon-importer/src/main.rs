use database_structs::OfficialCard;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
struct PokemonRelease {
    date: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct PokemonPictureInner {
    image: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct PokemonPictureOuter {
    front: PokemonPictureInner,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct PokemonNumber {
    printed: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct PokemonCard {
    set: String,
    id: String,
    name: String,
    number: Option<PokemonNumber>,
    rarity: Option<String>,
    released: PokemonRelease,
    picture: Option<PokemonPictureOuter>,
    #[serde(rename = "cardType")]
    card_type: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct PokemonCards {
    cards: Vec<PokemonCard>,
}

#[tokio::main]
async fn main() {
    let body = reqwest::get("https://pokemon.cardcorpus.com/v1/cards/english.json")
        .await
        .unwrap()
        .text()
        .await
        .unwrap();

    let cards: PokemonCards = serde_json::from_str(&body).unwrap();

    let database = welds::connections::connect("sqlite://meow.db")
        .await
        .unwrap();
    for card in cards.cards {
        // Discard every card without a number
        let mut card_obj = OfficialCard::new();
        card_obj.set = card.set;
        card_obj.name = card.name;
        if let Some(card_number) = card.number {
            card_obj.number = Some(card_number.printed);
        }
        card_obj.rarity = card.rarity;
        card_obj.released = card.released.date;
        if card_obj.released.chars().count() == 4 {
            card_obj.released = [&card_obj.released, "-01"].concat();
        }
        if let Some(picture) = card.picture {
            card_obj.picture = Some(picture.front.image);
        }
        if let Some(card_type) = card.card_type {
            card_obj.card_type = card_type;
        }
        println!("saving: {:?}", card_obj);
        // TODO: save these as a bulk operation instead of individually
        let err = card_obj.save(&database).await;
        if err.is_err() {
            println!(
                "Failed to save {:?} - {}: {err:?}",
                card_obj.number, card_obj.set
            );
        }
    }
    println!("Finished list!!!");
}
