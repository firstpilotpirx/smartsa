package shop;

public class Cart {
    private int items;

    public int addItem(int count) {
        items += count;
        return items;
    }
}
