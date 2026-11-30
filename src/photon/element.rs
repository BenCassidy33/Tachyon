use scraper::ElementRef;

pub struct Element<'a> {
    inner: ElementRef<'a>,
}
