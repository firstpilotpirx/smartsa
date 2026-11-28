"""Invented review routes: sample code for the start rules, not a real project."""

from fastapi import APIRouter, Depends

from .auth import current_user
from .db import Session, get_db
from .models import Review

router = APIRouter()


@router.delete("/reviews/{review_id}")
def delete_review(review_id: int, db: Session = Depends(get_db)):
    review = db.get(Review, review_id)
    db.delete(review)
    db.commit()


@router.patch("/reviews/{review_id}")
def edit_review_text(review_id: int, text: str, user=Depends(current_user), db: Session = Depends(get_db)):
    review = db.query(Review).filter_by(id=review_id, author_id=user.id).one()
    review.text = text
    db.commit()
