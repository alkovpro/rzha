from django import forms


class FeedbackForm(forms.Form):
    title = forms.CharField(min_length=2, max_length=40)
    rating = forms.IntegerField(min_value=1, max_value=5)
    notify = forms.BooleanField(required=False)
    category = forms.ChoiceField(choices=[("question", "Question"), ("comment", "Comment")])


from .models import Submission


class SubmissionForm(forms.ModelForm):
    class Meta:
        model = Submission
        fields = ("title", "rating", "notify")
