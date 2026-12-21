from django.db import models


class Category(models.Model):
    slug = models.SlugField(unique=True)
    title = models.CharField(max_length=100)


class CategoryAlias(models.Model):
    category = models.ForeignKey(Category, on_delete=models.CASCADE)
    slug = models.SlugField(unique=True)


class Product(models.Model):
    title = models.CharField(max_length=120)
    available = models.BooleanField(default=True)
    category = models.ForeignKey(Category, null=True, on_delete=models.SET_NULL)
    stock = models.IntegerField(null=True)


class Submission(models.Model):
    title = models.CharField(max_length=120, unique=True)
    rating = models.IntegerField()
    notify = models.BooleanField(default=False)
